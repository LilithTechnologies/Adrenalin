import { Engine } from "./engine.js";

let engine;

const jobs = {
  start: async (wasm, model) => void (engine = await Engine.start(wasm, model)),
  wanted: (paths) => engine.json("wanted", JSON.stringify(paths)),
  read: (source) => engine.call("read_source", source),
  judge: (repo, read) => {
    for (const [path, packed] of read) engine.call("add", path, packed);
    return engine.json("judge", repo);
  },
};

let last = Promise.resolve();

onmessage = ({ data: { id, job, inputs } }) => {
  last = last.then(async () => {
    try {
      postMessage({ id, result: await jobs[job](...inputs) });
    } catch (e) {
      postMessage({ id, error: e.message });
    }
  });
};
