const MOST = 16;

// a module that uses f32x4.relaxed_madd
const FUSED = Uint8Array.of(0, 97, 115, 109, 1, 0, 0, 0, 1, 8, 1, 96, 3, 123, 123, 123, 1, 123, 3, 2, 1, 0, 10, 13, 1, 11, 0, 32, 0, 32, 1, 32, 2, 253, 133, 2, 11);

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
  const [wasm, model] = await Promise.all([WebAssembly.validate(FUSED) ? "adrenalin-fused.wasm" : "adrenalin.wasm", "adrenalin.model"].map(get));
  const members = Array.from({ length: Math.min(navigator.hardwareConcurrency || 2, MOST) }, () => new Member());
  await Promise.all(members.map((m) => m.run("start", wasm, model)));
  return {
    size: members.length,
    run: (...job) => members.reduce((a, b) => (b.waiting.size < a.waiting.size ? b : a)).run(...job),
  };
}
