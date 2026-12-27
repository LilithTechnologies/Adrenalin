& {
    $ErrorActionPreference = 'Stop'
    [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12

    $repo = if ($env:ADRENALIN_REPO) { $env:ADRENALIN_REPO } else { 'LilithTechnologies/Adrenalin' }
    $dir = if ($env:ADRENALIN_DIR) { $env:ADRENALIN_DIR } else { Join-Path $env:LOCALAPPDATA 'Programs\adrenalin' }
    $releases = "https://github.com/$repo/releases"
    $latest = @{ stable = "$releases/latest/download"; canary = "$releases/download/channel-canary" }
    $file = 'adrenalin-x86_64-pc-windows-msvc.exe'
    $temp = Join-Path ([IO.Path]::GetTempPath()) "adrenalin-$([Guid]::NewGuid())"

    function Write-Step($mark, $color, $text) {
        Write-Host "  $mark " -ForegroundColor $color -NoNewline
        Write-Host $text
    }

    Add-Type -AssemblyName System.Net.Http
    $http = [Net.Http.HttpClient]::new()

    function Get-File($url, $name) {
        try {
            $answer = $http.GetAsync($url).GetAwaiter().GetResult()
            if ([int]$answer.StatusCode -eq 404) { return $false }
            [void]$answer.EnsureSuccessStatusCode()
            [IO.File]::WriteAllBytes((Join-Path $temp $name), $answer.Content.ReadAsByteArrayAsync().GetAwaiter().GetResult())
            $true
        }
        catch {
            throw "Could not reach GitHub. Check your connection and try again.`n    $($_.Exception.GetBaseException().Message)"
        }
    }

    try {
        Write-Host "`n  adrenalin" -ForegroundColor Magenta -NoNewline
        Write-Host " installer`n" -ForegroundColor DarkGray

        $channel = $env:ADRENALIN_CHANNEL
        foreach ($arg in $args) {
            switch ($arg) {
                '--canary' { $channel = 'canary' }
                '--stable' { $channel = 'stable' }
                default { throw "Unknown option $arg. The options are --stable and --canary." }
            }
        }
        if ($channel -and -not $latest.ContainsKey($channel)) { throw "Unknown channel $channel. The channels are stable and canary." }
        if (-not [Environment]::Is64BitOperatingSystem) { throw 'Adrenalin needs 64-bit Windows.' }

        New-Item -ItemType Directory $temp | Out-Null
        $wanted = if ($channel) { $channel } else { 'stable' }
        $found = Get-File "$($latest[$wanted])/VERSION" 'VERSION'
        if (-not $found -and -not $channel) {
            Write-Step '!' Yellow 'No stable release yet, using the latest canary build'
            $wanted = 'canary'
            $found = Get-File "$($latest[$wanted])/VERSION" 'VERSION'
        }
        if (-not $found) {
            $hint = if ($wanted -eq 'stable') { ' Use --canary for the latest canary build.' } else { '' }
            throw "There is no $wanted release yet.$hint"
        }

        $version = (Get-Content "$temp\VERSION" -Raw).Trim()
        Write-Step '>' Cyan "Downloading $version"
        if (-not (Get-File "$releases/download/v$version/$file" $file) -or -not (Get-File "$releases/download/v$version/SHA256SUMS" 'SHA256SUMS')) {
            throw "Release $version has no Windows build."
        }
        $line = Select-String -Path "$temp\SHA256SUMS" -Pattern "\s\*?$([regex]::Escape($file))$" | Select-Object -First 1
        $want = if ($line) { ($line.Line -split '\s+')[0] }
        $stream = [IO.File]::OpenRead("$temp\$file")
        try { $got = [BitConverter]::ToString([Security.Cryptography.SHA256]::Create().ComputeHash($stream)) -replace '-' }
        finally { $stream.Dispose() }
        if (-not $want -or $got -ne $want) { throw 'The download is damaged, so nothing was installed. Please try again.' }
        Write-Step '+' Green 'Checksum matches'

        New-Item -ItemType Directory -Force $dir | Out-Null
        $exe = Join-Path $dir 'adrenalin.exe'
        if (Test-Path $exe) {
            Remove-Item "$exe.old" -Force -ErrorAction SilentlyContinue
            Rename-Item $exe 'adrenalin.exe.old'
        }
        Move-Item "$temp\$file" $exe
        Remove-Item "$exe.old" -Force -ErrorAction SilentlyContinue
        Write-Step '+' Green "Installed to $exe"

        $path = [Environment]::GetEnvironmentVariable('Path', 'User')
        if (($path -split ';') -notcontains $dir) {
            [Environment]::SetEnvironmentVariable('Path', (@($path, $dir) | Where-Object { $_ }) -join ';', 'User')
            Write-Step '+' Green 'Added to your PATH'
        }
        if (($env:Path -split ';') -notcontains $dir) { $env:Path += ";$dir" }
        Write-Host "`n  Try it: " -NoNewline
        Write-Host "adrenalin scan .`n" -ForegroundColor Cyan
    }
    catch {
        Write-Step 'x' Red $_.Exception.Message
        Write-Host ''
        if ($PSCommandPath) { exit 1 }
    }
    finally {
        $http.Dispose()
        Remove-Item $temp -Recurse -Force -ErrorAction SilentlyContinue
    }
} @args
