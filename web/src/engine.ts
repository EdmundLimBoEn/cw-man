export type Settings = {
  wpm: number;
  effective: number;
  pitch: number;
  spacing: number;
  filter: number;
  difficulty: number;
  air: boolean;
  band: number;
  tolerance: number;
  mode: "straight" | "A" | "B";
  call: string;
  name: string;
  koch: boolean;
  shuffle: boolean;
  preset: string;
};
export type Level = {
  title: string;
  items: string[];
  challenge: boolean;
  kind: string;
};
export type Training = {
  progress: object;
  session: object;
  target: string;
  pattern: string;
  items: string[];
  rings: Record<string, number>;
  correct: boolean | null;
  complete: boolean;
  failed: boolean;
  mistakes: number;
  wpm: number;
  attempts: number;
  hits: number;
};
export type Contact = {
  state: object;
  phase: "receive" | "checked" | "send" | "done";
  partner: string;
  rx: string;
  tx: string;
  wpm: number;
  feedback: string;
  accepted: boolean;
  accuracy: number;
  yours: string;
  sent: string;
};
export type Decoded = {
  text: string;
  pattern: string;
  wpm: number;
  ratio: number;
  spacing: number;
  timingOk: boolean;
  errors: number[];
};

interface Core {
  memory: WebAssembly.Memory;
  cw_alloc(size: number): number;
  cw_dealloc(ptr: number, size: number): void;
  cw_request(ptr: number): number;
  cw_free(ptr: number): void;
  cw_audio(ptr: number): number;
  cw_audio_len(): number;
}
let core: Core;
const encoder = new TextEncoder();
const decoder = new TextDecoder();

export async function init(module?: WebAssembly.Module) {
  const instance = module
    ? new WebAssembly.Instance(module)
    : (await WebAssembly.instantiateStreaming(fetch("/core.wasm"))).instance;
  core = instance.exports as unknown as Core;
  return instance;
}

function withInput<T>(req: object, fn: (address: number) => T): T {
  const bytes = encoder.encode(JSON.stringify(req));
  const size = bytes.length + 1;
  const address = core.cw_alloc(size);
  try {
    new Uint8Array(core.memory.buffer, address, size).set(bytes);
    return fn(address);
  } finally {
    core.cw_dealloc(address, size);
  }
}

export function ask<T>(req: object): T {
  return withInput(req, (address) => {
    const pointer = core.cw_request(address);
    try {
      const view = new Uint8Array(core.memory.buffer, pointer);
      const result = JSON.parse(
        decoder.decode(view.subarray(0, view.indexOf(0))),
      );
      if (result?.error) throw new Error(result.error);
      return result as T;
    } finally {
      core.cw_free(pointer);
    }
  });
}

export function pcm(req: object): Float32Array {
  return withInput(req, (address) => {
    const start = core.cw_audio(address);
    return new Float32Array(
      core.memory.buffer,
      start,
      core.cw_audio_len(),
    ).slice();
  });
}
