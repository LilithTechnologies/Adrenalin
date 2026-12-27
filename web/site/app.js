import { download, list, parse } from "./github.js";
import { pool } from "./pool.js";
import { show } from "./result.js";

const DOWNLOADS = 48;
const $ = (id) => document.getElementById(id);
let ready;
let current = new AbortController();

function view(name) {
  for (const id of ["home", "scan", "result"]) $(id).hidden = id !== name;
  $("again").hidden = name !== "result";
}

function progress(done, total, now, share = 0) {
  $("count").textContent = total ? `${done} of ${total} files` : "";
  $("now").textContent = now;
  $("bar").firstElementChild.style.width = `${share}%`;
  $("bar").setAttribute("aria-valuenow", Math.round(share));
}

function engine() {
  ready ??= pool().catch((e) => {
    ready = null;
    throw e;
  });
  return ready;
}

async function scan(repo, signal) {
  progress(0, 0, "loading the model");
  const workers = await engine();
  signal.throwIfAborted();
  progress(0, 0, "listing files");
  const { files, total, truncated } = await list(repo, (all) => workers.run("wanted", all), signal);
  if (!files.length) throw new Error("no code found in this repo.");

  const [read, sources, queue] = [[], new Map(), [...files]];
  const bytes = files.reduce((n, f) => n + f.size, 0);
  let [done, lost, passed] = [0, 0, 0];
  const take = async () => {
    for (let file; (file = queue.shift()); ) {
      const { path, size } = file;
      const source = await download(repo, path, signal).catch(() => null);
      signal.throwIfAborted();
      if (source) {
        read.push([path, await workers.run("read", source)]);
        sources.set(path, source);
      } else {
        lost++;
      }
      signal.throwIfAborted();
      passed += size;
      progress(++done, files.length, `reading ${path}`, (100 * passed) / (bytes || 1));
    }
  };
  await Promise.all(Array.from({ length: DOWNLOADS }, take));
  if (!sources.size) throw new Error("could not download the files. try again.");
  progress(done, files.length, "adding it up", 100);
  const report = await workers.run("judge", repo, read);
  if (!report.files.length) throw new Error("no code found in this repo.");
  return { report, sources, total, truncated, lost };
}

function typed() {
  const text = location.hash.slice(1);
  try {
    return decodeURIComponent(text);
  } catch {
    return text;
  }
}

async function open() {
  current.abort();
  current = new AbortController();
  const { signal } = current;
  const text = typed();
  const repo = parse(text);
  $("problem").textContent = text && !repo ? "write it like owner/repo." : "";
  $("repo").value = text;
  document.title = repo ? `${repo} · adrenalin`.toLowerCase() : "adrenalin";
  if (!repo) {
    view("home");
    return $("repo").focus();
  }
  $("name").textContent = repo;
  view("scan");
  try {
    const found = await scan(repo, signal);
    if (signal.aborted) return;
    $("result").replaceChildren(...show(found));
    view("result");
  } catch (e) {
    if (signal.aborted) return;
    $("problem").textContent = e instanceof TypeError ? "could not reach github. are you online?" : e.message;
    view("home");
  }
}

$("form").addEventListener("submit", (e) => {
  e.preventDefault();
  const text = $("repo").value.trim();
  const next = `#${parse(text) ?? encodeURIComponent(text)}`;
  if (location.hash === next) open();
  else location.hash = next;
});
addEventListener("hashchange", open);
engine().catch(() => {});
open();
