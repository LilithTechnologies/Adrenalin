const MOST = 8;

class Member {
  waiting = new Map();
  next = 0;

  constructor() {
    this.worker = new Worker("worker.js", { type: "module" });
    this.worker.onmessage = ({ data: { id, result, error } }) => {
      const [done, fail] = this.waiting.get(id);
      this.waiting.delete(id);
      error === undefined ? done(result) : fail(new Error(error));
    };
    this.worker.onerror = (e) => {
      for (const [, fail] of this.waiting.values()) fail(new Error(e.message || "a worker failed"));
      this.waiting.clear();
    };
  }

  run(job, ...inputs) {
    return new Promise((done, fail) => {
      this.waiting.set(this.next, [done, fail]);
      this.worker.postMessage({ id: this.next++, job, inputs });
    });
  }
}

async function get(file) {
  const response = await fetch(file);
  if (!response.ok) throw new Error("could not load the model. try again.");
  return response.arrayBuffer();
}

export async function pool() {
  const [wasm, model] = await Promise.all(["adrenalin.wasm", "adrenalin.model"].map(get));
  const members = Array.from({ length: Math.min(navigator.hardwareConcurrency || 2, MOST) }, () => new Member());
  await Promise.all(members.map((m) => m.run("start", wasm, model)));
  return {
    size: members.length,
    run: (...job) => members.reduce((a, b) => (b.waiting.size < a.waiting.size ? b : a)).run(...job),
  };
}
