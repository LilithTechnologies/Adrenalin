const text = new TextEncoder();

export class Engine {
  static async start(wasm, model) {
    const engine = new Engine();
    const { instance } = await WebAssembly.instantiate(wasm, {});
    engine.wasm = instance.exports;
    engine.call("load", new Uint8Array(model));
    return engine;
  }

  call(name, ...inputs) {
    const { memory, input, output, output_len } = this.wasm;
    inputs.forEach((x, slot) => {
      const bytes = typeof x === "string" ? text.encode(x) : x;
      const at = input(slot, bytes.length);
      new Uint8Array(memory.buffer, at, bytes.length).set(bytes);
    });
    const ok = this.wasm[name]();
    const out = new Uint8Array(memory.buffer, output(), output_len()).slice();
    if (!ok) throw new Error(new TextDecoder().decode(out));
    return out;
  }

  json(name, ...inputs) {
    return JSON.parse(new TextDecoder().decode(this.call(name, ...inputs)));
  }
}
