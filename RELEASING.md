# Releasing

Push to a branch and the rest happens by itself.

| Branch | What comes out | Who gets it |
|---|---|---|
| `canary` | a pre-release such as `0.3.0-canary.4` | people on the canary channel |
| `master` | a release such as `0.3.0` | everyone |

Work goes to `canary` first. When it has proven itself, merge `canary` into `master`.

The version comes from the commit messages since the last release:

| Commit | Next version |
|---|---|
| `fix: ...`, `perf: ...`, `refactor: ...` | 0.2.3 → 0.2.4 |
| `feat: ...` | 0.2.3 → 0.3.0 |
| `feat!: ...` or `BREAKING CHANGE` | 1.2.3 → 2.0.0, and 0.2.3 → 0.3.0 before 1.0 |
| only `docs`, `ci`, `chore`, `test`, `style` | no release |

The number lives in the git tag. The one in `Cargo.toml` is never used for a release.

## Keys

There are two, on purpose.

The **release key** signs the program and has to live in GitHub, as the secret
`ADRENALIN_RELEASE_KEY`. Set it up once:

    cargo run --release --example release -- keygen release.key
    gh secret set ADRENALIN_RELEASE_KEY < release.key

In PowerShell the second line is `Get-Content release.key | gh secret set ADRENALIN_RELEASE_KEY`.
Then move `release.key` somewhere safe and offline. If it is lost or replaced, installed
copies stop updating and people have to run the install script again.

The **model key** signs models and never goes near GitHub.

## Models

    cargo run --release --example release -- model <model key> adrenalin.model 1 out

Upload what is in `out` to `/adrenalin` on the CDN: first the model, then `latest.json`.
The version is a whole number that goes up each time. `latest.json` must not be cached.
