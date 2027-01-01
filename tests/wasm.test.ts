import { expect, test } from "bun:test";

type Core = {
  memory: WebAssembly.Memory;
  cw_alloc(length: number): number;
  cw_dealloc(pointer: number, length: number): void;
  cw_request(pointer: number): number;
  cw_free(pointer: number): void;
  cw_audio(pointer: number): number;
  cw_audio_len(): number;
};

const binary = await Bun.file(
  new URL("../dist/core.wasm", import.meta.url),
).arrayBuffer();
const { instance } = await WebAssembly.instantiate(binary, {});
const core = instance.exports as unknown as Core;
const encoder = new TextEncoder();
const decoder = new TextDecoder("utf-8", { fatal: true });

function withInput<T>(raw: string, run: (ptr: number) => T) {
  const input = encoder.encode(raw + "\0");
  const ptr = core.cw_alloc(input.length);
  expect(ptr).toBeGreaterThan(0);
  try {
    new Uint8Array(core.memory.buffer, ptr, input.length).set(input);
    return run(ptr);
  } finally {
    core.cw_dealloc(ptr, input.length);
  }
}

function readResponse(ptr: number) {
  expect(ptr).toBeGreaterThan(0);
  try {
    // A request may grow memory and invalidate every earlier typed array.
    const bytes = new Uint8Array(core.memory.buffer);
    const end = bytes.indexOf(0, ptr);
    expect(end).toBeGreaterThan(ptr);
    return JSON.parse(decoder.decode(bytes.subarray(ptr, end)));
  } finally {
    core.cw_free(ptr);
  }
}

function ask(request: object) {
  return readResponse(withInput(JSON.stringify(request), core.cw_request));
}

function audio(request: object) {
  const ptr = withInput(
    JSON.stringify({ ...request, op: "audio" }),
    core.cw_audio,
  );
  const length = core.cw_audio_len();
  expect(ptr % Float32Array.BYTES_PER_ELEMENT).toBe(0);
  expect(ptr).toBeGreaterThan(0);
  expect(length).toBeGreaterThan(0);
  return new Float32Array(core.memory.buffer, ptr, length).slice();
}

const settings = {
  rate: 24000,
  wpm: 20,
  effective: 20,
  spacing: 0,
  pitch: 600,
  air: false,
  seed: 27,
  difficulty: 2,
  filter: 500,
  band: 20,
};

test("input buffers can be freed with the original UTF-8 byte count", () => {
  for (const raw of ["", "a".repeat(14), "·".repeat(128), "x".repeat(4096)]) {
    const length = encoder.encode(raw).length + 1;
    withInput(raw, (ptr) => {
      const bytes = new Uint8Array(core.memory.buffer, ptr, length);
      expect(bytes[length - 1]).toBe(0);
      expect(decoder.decode(bytes.subarray(0, -1))).toBe(raw);
    });
  }
});

test("live responses survive other allocations, malformed JSON and unknown operations", () => {
  const ptr = withInput(
    JSON.stringify({ op: "encode", text: "73 <SK>" }),
    core.cw_request,
  );
  const bad = readResponse(withInput("{", core.cw_request));
  expect(bad.error).toBeString();
  expect(ask({ op: "unsupported" }).error).toBeString();
  for (const seed of [0, 1, 1234, 0xffffffff]) {
    const call = ask({ op: "call", seed });
    expect(ask({ op: "valid", call })).toBe(true);
    expect(ask({ op: "call", seed })).toBe(call);
  }
  const pattern = readResponse(ptr);
  expect(pattern).toBe("--... ...-- / ...-.-");
  expect(ask({ op: "decode", pattern })).toBe("73 <SK>");
});

test("scheduled marks survive a JSON round trip through the keyer", () => {
  const text = "CQ 9V1AB/P <SK>";
  const marks = ask({ ...settings, op: "timeline", text });
  const result = ask({
    op: "decodeKey",
    marks,
    wpm: settings.wpm,
    tolerance: 0.2,
    now: marks.at(-1)[1],
    flush: true,
  });
  expect(result.text).toBe(text);
  expect(result.pattern).toBe(ask({ op: "encode", text }));
  expect(result.timingOk).toBe(true);
  expect(result.errors).toEqual([]);
  expect(result.wpm).toBeCloseTo(20);
});

test("on-air copy feedback preserves UTF-8 alignment marks and opaque contact state", () => {
  const contact = {
    op: "qso",
    preset: "pota",
    seed: 0,
    air: true,
    wpm: 20,
    call: "K0EDL",
    name: "EDMUND",
  };
  const first = ask({ ...contact, action: "start", text: "" });
  expect(first.rx).toBe("K0EDL DE VK3ALT/P UR 579 579 IN AU-0123 NAME PETE BK");
  const graded = ask({
    ...contact,
    state: first.state,
    action: "check",
    text: first.rx.replace("0123", "023"),
  });
  expect(graded.phase).toBe("checked");
  expect(graded.sent).toBe(first.rx);
  expect(graded.yours).toBe(first.rx.replace("0123", "0·23"));
  expect(graded.accuracy).toBeLessThan(100);
  const retry = ask({
    ...contact,
    state: graded.state,
    action: "slower",
    text: "",
  });
  expect(retry.phase).toBe("receive");
  expect(retry.rx).toBe(first.rx);
  expect(retry.wpm).toBeLessThan(first.wpm);
});

test("clean PCM follows the dit, gap and dah in the published timeline", () => {
  const request = { ...settings, text: "ET" };
  const marks = ask({ ...request, op: "timeline" });
  expect(marks).toEqual([
    [0, 60],
    [240, 420],
  ]);
  const pcm = audio(request);
  const samplesPerMs = request.rate / 1000;
  expect(pcm.length).toBeGreaterThanOrEqual(marks[1][1] * samplesPerMs);
  expect(
    pcm.every((sample) => Number.isFinite(sample) && Math.abs(sample) <= 1),
  ).toBe(true);
  for (const [start, end] of marks) {
    const tone = pcm.subarray(start * samplesPerMs, end * samplesPerMs);
    expect(tone.some((sample) => Math.abs(sample) > 0.1)).toBe(true);
    expect(Math.abs(tone[0])).toBeLessThan(0.01);
    expect(Math.abs(tone[tone.length - 1])).toBeLessThan(0.01);
  }
  const gap = pcm.subarray(
    marks[0][1] * samplesPerMs,
    marks[1][0] * samplesPerMs,
  );
  expect(gap.every((sample) => Math.abs(sample) < 0.0001)).toBe(true);
});

test("seeded channel playback is reproducible after replacing the borrowed PCM buffer", () => {
  const request = { ...settings, air: true, text: "CQ DE K0EDL" };
  const original = audio(request);
  expect(
    original.every(
      (sample) => Number.isFinite(sample) && Math.abs(sample) <= 1,
    ),
  ).toBe(true);
  const changed = audio({ ...request, seed: request.seed + 1 });
  expect(original.some((sample, i) => sample !== changed[i])).toBe(true);
  const replay = audio(request);
  expect(replay.length).toBe(original.length);
  expect(original.every((sample, i) => sample === replay[i])).toBe(true);
});
