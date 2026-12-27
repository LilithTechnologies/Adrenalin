# adrenalin

Point it at a project and it tells you how much of the code was written by AI, which
files, which lines, and, when it can tell, which model wrote them.

    adrenalin scan path/to/project

It runs on your own computer, on the CPU. The program is under a megabyte and the model
is about five. Your code never leaves your machine.

## Installing it

macOS and Linux:

    curl -fsSL https://raw.githubusercontent.com/LilithTechnologies/Adrenalin/master/install.sh | sh

Windows, in PowerShell:

    irm https://raw.githubusercontent.com/LilithTechnologies/Adrenalin/master/install.ps1 | iex

You get the newest stable release, or the newest canary build if there is no stable one
yet. To pick canary yourself, add `--canary`:

    curl -fsSL https://raw.githubusercontent.com/LilithTechnologies/Adrenalin/master/install.sh | sh -s -- --canary
    & ([scriptblock]::Create((irm https://raw.githubusercontent.com/LilithTechnologies/Adrenalin/master/install.ps1))) --canary

No admin rights needed. To remove it, delete the file it says it installed, and the
`adrenalin` folder in `~/.local/share`, `~/Library/Application Support` or `%LOCALAPPDATA%`.

## Using it

    adrenalin scan .                      a whole project
    adrenalin scan src/main.py            one file, line by line
    adrenalin scan . --json --lines       everything, for scripts
    adrenalin scan . --fail-above 30      exits with status 2 above 30%

Files that git ignores are skipped, and so are folders like `node_modules`.

A project always gets a range next to its percentage. The low end counts only the lines
it is sure are AI. The high end also counts the lines it can't decide on. If the range is
wide, believe the range and not the number in the middle.

## In the browser

There is also a small web page that scans public GitHub repos without installing anything. See [web](web/README.md).

## Please read this before accusing anyone

It gets things wrong. Short, tidy files such as tests, examples and config look alike no
matter who wrote them, and those are where most false alarms come from. "Human" was
learned from code written before mid-2021, so a person with a very modern style has a
harder time than they should. Naming the exact model is much shakier than telling AI from
human, which is why you'll often see "model unsure".

So use it to decide where to look. Don't use it as proof, and definitely not on its own to
fail a student or reject a contributor.

## Updates

The first scan downloads the model. After that a scan looks for a newer model and a newer
program at most once a day, once your result is already on screen.

    adrenalin update                    get both now
    adrenalin update --check            just look
    adrenalin update --rollback         the last model was better, go back and stay there
    adrenalin update --channel canary   get every build early, `stable` goes back

The check downloads two small files. It sends nothing about you or your code. Everything is
signed, and the program refuses what isn't, even if it comes from our own server.

Set `ADRENALIN_OFFLINE=1` to turn all of this off. It is already off when `CI` is set, so
builds don't change under you. There, pass a model with `--model` or `ADRENALIN_MODEL`.

## Building it

You need Rust and a C compiler, plus `curl` for updates (Windows, macOS and nearly every
Linux have it).

    cargo test
    cargo build --release

A build of your own gets new models but never replaces itself. How releases are made is in
[RELEASING.md](RELEASING.md).

## License

The code is Apache 2.0: use it, change it, sell things built with it, keep the notice.

The model file is separate and for noncommercial use only, because some of the data it
learned from is.
