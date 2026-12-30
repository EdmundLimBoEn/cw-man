import assert from "node:assert/strict"
import {readFileSync} from "node:fs"

const module = new WebAssembly.Module(readFileSync(new URL("../target/web/vail.wasm", import.meta.url)))
let Processor
globalThis.AudioWorkletProcessor = class {
  messages = []
  port = {postMessage: message => this.messages.push(message)}
}
globalThis.registerProcessor = (name, ctor) => {
  assert.equal(name, "cw-man-vail")
  Processor = ctor
}
await import("../target/web/vail-worklet.js")

function decode(rate, samples) {
  globalThis.sampleRate = rate
  const p = new Processor({processorOptions: {module}})
  for (let i = 0; i < samples.length; i += 128)
    p.process([[samples.subarray(i, i + 128)]])
  p.port.onmessage({data: "finish"})
  assert.equal(p.process([[]]), false)
  assert.equal(p.messages.at(-1).done, true)
  return p.messages
}

assert.deepEqual(WebAssembly.Module.imports(module), [])
assert(decode(48000, new Float32Array(96000)).every(m => !m.text))

// CQ CQ CQ DE at 20 WPM, ending on the final mark.
const units = "0000000" + "1110101110100011101110101110000000".repeat(3) + "11101010001"
for (const rate of [8000, 44100, 48000]) {
  const pcm = Float32Array.from({length: units.length * rate * 0.06}, (_, i) =>
    units[Math.floor(i / (rate * 0.06))] === "1" ? 0.4 * Math.sin(i * 2 * Math.PI * 600 / rate) : 0)
  const messages = decode(rate, pcm)
  const last = messages.at(-1)
  assert.equal(last.text.trim(), "CQ CQ CQ DE")
  assert(Math.abs(last.pitch - 600) < 10)
  assert(Math.abs(last.wpm - 20) <= 1)
  assert(messages.some(m => !m.done && m.text.includes("CQ")))
  console.log(rate, "Hz", last)
}
