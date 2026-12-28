import { execFileSync } from "node:child_process";
import { createPublicKey, verify } from "node:crypto";
import { cpSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

const CDN = "https://ai-cdn-02.lilith.re/adrenalin";
const KEY = "2d4431e1ef86e059f9b6e05edce5334d34fb512c6bd357fa4559b4e576f1ba09";
const ENGINE = 1;
const root = fileURLToPath(new URL("..", import.meta.url));
const out = `${root}/web/dist`;

const key = createPublicKey({ key: { kty: "OKP", crv: "Ed25519", x: Buffer.from(KEY, "hex").toString("base64url") }, format: "jwk" });
const check = (data, signature) => {
  if (!verify(null, data, key, Buffer.from(signature, "hex"))) throw new Error("the model is not signed by the makers of adrenalin");
};

async function get(file) {
  if (process.argv[2]) return readFileSync(`${process.argv[2]}/${file}`);
  const response = await fetch(`${CDN}/${file}`);
  if (!response.ok) throw new Error(`cannot fetch ${file}: ${response.status}`);
  return Buffer.from(await response.arrayBuffer());
}

const engines = { adrenalin: "+simd128", "adrenalin-fused": "+simd128,+relaxed-simd" };
for (const [name, features] of Object.entries(engines)) {
  execFileSync("cargo", ["build", "--locked", "--release", "-p", "adrenalin-web", "--target", "wasm32-unknown-unknown", "--target-dir", `target/${name}`], {
    cwd: root, stdio: "inherit", env: { ...process.env, RUSTFLAGS: `-C target-feature=${features}` },
  });
}
const note = JSON.parse(await get("latest.json"));
check(Buffer.from(note.body), note.signature);
const release = JSON.parse(note.body);
if (release.engine > ENGINE) throw new Error("this model needs a newer engine");
const model = await get(release.file);
check(model, release.signature);

rmSync(out, { recursive: true, force: true });
mkdirSync(out, { recursive: true });
cpSync(`${root}/web/site`, out, { recursive: true });
for (const name of Object.keys(engines)) {
  cpSync(`${root}/target/${name}/wasm32-unknown-unknown/release/adrenalin_web.wasm`, `${out}/${name}.wasm`);
}
writeFileSync(`${out}/adrenalin.model`, model);
console.log(`web/dist is ready, with model ${release.version}`);
