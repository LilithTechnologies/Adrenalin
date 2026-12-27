const LIMIT = 1500;
const MAX_BYTES = 1_000_000;
const NAME = /^[\w.-]+$/;
const LINK = "120000";

export function parse(text) {
  const [owner, repo] = text.trim().replace(/^(https?:\/\/)?(www\.)?github\.com\//i, "").split(/[/?#]/);
  const name = repo?.replace(/\.git$/, "");
  const fine = [owner, name].every((x) => x && NAME.test(x) && !/^\.+$/.test(x));
  return fine ? `${owner}/${name}` : null;
}

function problem(response) {
  if (response.status === 404) return "no public repo with that name.";
  if (response.status === 409) return "this repo is empty.";
  if (response.status === 403 || response.status === 429) {
    const reset = Number(response.headers.get("x-ratelimit-reset")) * 1000;
    const minutes = Math.ceil((reset - Date.now()) / 60_000);
    return `github wants a break. try again in ${minutes > 1 ? `${minutes} minutes` : "a minute"}.`;
  }
  return `github had a problem (${response.status}). try again.`;
}

function sample(files) {
  if (files.length <= LIMIT) return files;
  return Array.from({ length: LIMIT }, (_, i) => files[Math.floor((i * files.length) / LIMIT)]);
}

export async function list(repo, wanted, signal) {
  const response = await fetch(`https://api.github.com/repos/${repo}/git/trees/HEAD?recursive=1`, { signal });
  if (!response.ok) throw new Error(problem(response));
  const { tree, truncated } = await response.json();
  const blobs = tree.filter((x) => x.type === "blob" && x.mode !== LINK && x.size <= MAX_BYTES);
  const keep = await wanted(blobs.map((x) => x.path));
  const code = blobs.filter((_, i) => keep[i]);
  const files = sample(code).sort((a, b) => b.size - a.size);
  return { files, total: code.length, truncated };
}

export async function download(repo, path, signal) {
  const url = `https://raw.githubusercontent.com/${repo}/HEAD/${path.split("/").map(encodeURIComponent).join("/")}`;
  for (let left = 2; ; left--) {
    try {
      const response = await fetch(url, { signal });
      if (response.ok) return new Uint8Array(await response.arrayBuffer());
      if (response.status === 404 || !left) return null;
    } catch (e) {
      if (signal.aborted || !left) throw e;
    }
    await new Promise((done) => setTimeout(done, 500 * (3 - left)));
  }
}
