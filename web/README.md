# adrenalin on the web

A small page that tells you how much of a public GitHub repo AI wrote. It is the same engine as the command line tool, compiled to WebAssembly, so the answers are the same too. There is no server: your browser downloads the code from GitHub and reads it itself.

## Build it

You need Rust, Node 20 or newer, and the WebAssembly target:

```sh
rustup target add wasm32-unknown-unknown
node web/build.mjs
```

This fetches the newest model, checks its signature, and puts everything in `web/dist`. Any host for plain files can serve that folder. To try it here:

```sh
npx serve web/dist
```

## Check it against the command line

```sh
cargo build --release
node web/check.mjs some/folder adrenalin.model target/release/adrenalin web/dist/adrenalin.wasm
```

There are two builds of the engine. `adrenalin-fused.wasm` is faster and used wherever the browser supports relaxed SIMD.

## Good to know

- Only public repos work. GitHub allows about 60 scans an hour from one address.
- Repos with more than 1,500 code files are sampled, and the page says so.
- Results have an address you can share: `#owner/repo`.
- The command line tool also skips files your `.gitignore` covers. The page does not, which only matters for ignored files that were committed anyway.
