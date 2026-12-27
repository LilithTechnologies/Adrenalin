& {
    $ErrorActionPreference = 'Stop'
    $ProgressPreference = 'SilentlyContinue'
    [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12

    $repo = if ($env:ADRENALIN_REPO) { $env:ADRENALIN_REPO } else { 'LilithTechnologies/Adrenalin' }
    $channel = if ($env:ADRENALIN_CHANNEL) { $env:ADRENALIN_CHANNEL } else { 'stable' }
    $dir = if ($env:ADRENALIN_DIR) { $env:ADRENALIN_DIR } else { Join-Path $env:LOCALAPPDATA 'Programs\adrenalin' }
    $releases = "https://github.com/$repo/releases"
    $latest = switch ($channel) {
        'stable' { "$releases/latest/download" }
        'canary' { "$releases/download/channel-canary" }
        default { throw 'the channels are stable and canary' }
    }

    $file = 'adrenalin-x86_64-pc-windows-msvc.exe'
    $temp = Join-Path ([IO.Path]::GetTempPath()) ([Guid]::NewGuid())
    New-Item -ItemType Directory $temp | Out-Null
    try {
        try { Invoke-WebRequest -UseBasicParsing "$latest/VERSION" -OutFile "$temp\VERSION" }
        catch { throw "there is no $channel release yet" }
        $version = (Get-Content "$temp\VERSION" -Raw).Trim()
        Write-Host "  installing adrenalin $version"
        Invoke-WebRequest -UseBasicParsing "$releases/download/v$version/$file" -OutFile "$temp\$file"
        Invoke-WebRequest -UseBasicParsing "$releases/download/v$version/SHA256SUMS" -OutFile "$temp\SHA256SUMS"
        $want = (Select-String -Path "$temp\SHA256SUMS" -SimpleMatch " $file").Line -split '\s+' | Select-Object -First 1
        $stream = [IO.File]::OpenRead("$temp\$file")
        try { $got = [BitConverter]::ToString([Security.Cryptography.SHA256]::Create().ComputeHash($stream)) -replace '-' }
        finally { $stream.Dispose() }
        if (-not $want -or $got -ne $want) { throw 'the download is damaged' }

        New-Item -ItemType Directory -Force $dir | Out-Null
        $exe = Join-Path $dir 'adrenalin.exe'
        if (Test-Path $exe) {
            Remove-Item "$exe.old" -Force -ErrorAction SilentlyContinue
            Rename-Item $exe 'adrenalin.exe.old'
        }
        Move-Item "$temp\$file" $exe
        Remove-Item "$exe.old" -Force -ErrorAction SilentlyContinue
        Write-Host "  installed to $exe"
    }
    finally {
        Remove-Item $temp -Recurse -Force
    }

    $path = [Environment]::GetEnvironmentVariable('Path', 'User')
    if (($path -split ';') -notcontains $dir) {
        [Environment]::SetEnvironmentVariable('Path', (@($path, $dir) | Where-Object { $_ }) -join ';', 'User')
        Write-Host '  added it to your PATH, new terminals will find it'
    }
    if (($env:Path -split ';') -notcontains $dir) { $env:Path += ";$dir" }
    Write-Host '  try: adrenalin scan .'
}
