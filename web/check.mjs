import { execFileSync } from "node:child_process";
import { readdirSync, readFileSync, statSync } from "node:fs";
import { join, relative } from "node:path";
import { Engine } from "./site/engine.js";

const [root, model, cli, wasm] = process.argv.slice(2);
const walk = (dir) => readdirSync(dir).flatMap((n) => {
  const p = join(dir, n);
  return n.startsWith(".") || n === "node_modules" ? [] : statSync(p).isDirectory() ? walk(p) : [p];
});

const engine = await Engine.start(readFileSync(wasm), readFileSync(model));
const paths = walk(root).map((p) => relative(root, p).replaceAll("\\", "/"));
const keep = engine.json("wanted", JSON.stringify(paths));
const start = performance.now();
for (const p of paths.filter((_, i) => keep[i])) engine.call("add", p, engine.call("read_source", readFileSync(join(root, p))));
const ours = engine.json("judge", root);
const seconds = (performance.now() - start) / 1000;
const run = (threads) => {
  const t = performance.now();
  const out = execFileSync(cli, ["scan", root, "--json", "--lines", "--model", model, "--threads", threads], { env: { ...process.env, ADRENALIN_OFFLINE: "1" }, maxBuffer: 1 << 30 });
  return [JSON.parse(out), (performance.now() - t) / 1000];
};
const [theirs, one] = run("1");
let worst = 0, verdicts = 0, lines = 0, names = 0;
const by = new Map(theirs.files.map((f) => [f.path, f]));
for (const f of ours.files) {
  const g = by.get(f.path);
  if (!g) throw new Error(`only the browser engine read ${f.path}`);
  f.lines.forEach((l, i) => {
    lines++;
    worst = Math.max(worst, Math.abs(l.ai_probability - g.lines[i].ai_probability));
    verdicts += l.verdict !== g.lines[i].verdict;
    names += l.author !== g.lines[i].author;
  });
}
console.log(`files ${ours.files.length} / ${theirs.files.length}, lines ${lines}, ai ${ours.ai_percent} / ${theirs.ai_percent}`);
console.log(`largest difference ${worst.toExponential(1)}, other verdicts ${verdicts}, other names ${names}`);
console.log(`browser engine ${seconds.toFixed(1)}s, command line on one thread ${one.toFixed(1)}s`);
if (ours.files.length !== theirs.files.length || verdicts / lines > 0.001) process.exit(1);
