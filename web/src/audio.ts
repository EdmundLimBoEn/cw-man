import { pcm, type Settings } from "./engine";

let ctx: AudioContext | undefined;
let player: AudioBufferSourceNode | undefined;
let worker: Worker | undefined;
let generation = 0;
let origin: number | undefined;
let seekTime = 0;
export function playbackTime() {
  return origin === undefined ? seekTime : seekTime + clock() - origin;
}
let oscillator: OscillatorNode | undefined;
let gain: GainNode | undefined;

function context() {
  return (ctx ??= new AudioContext({ latencyHint: "interactive" }));
}
export function unlock() {
  const c = context();
  if (c.state !== "running") void c.resume();
}
export function clock() {
  return context().currentTime;
}

export function stop() {
  generation++;
  if (player) {
    player.onended = null;
    player.stop();
    player.disconnect();
    player = undefined;
  }
  worker?.terminate();
  worker = undefined;
}

export function play(
  text: string,
  settings: Settings,
  seed: number,
  onEnd: () => void,
  offset = 0,
) {
  stop();
  unlock();
  const id = generation;
  origin = undefined;
  seekTime = offset;
  const c = context();
  const rate = 24000;
  const request = { ...settings, op: "audio", text, rate, seed: seed >>> 0 };
  function start(samples: Float32Array) {
    if (id !== generation) return;
    worker?.terminate();
    worker = undefined;
    if (samples.length === 0) {
      queueMicrotask(onEnd);
      return;
    }
    const buffer = c.createBuffer(1, samples.length, rate);
    buffer.getChannelData(0).set(samples);
    const source = c.createBufferSource();
    player = source;
    source.buffer = buffer;
    source.connect(c.destination);
    source.onended = () => {
      source.disconnect();
      if (id === generation) {
        player = undefined;
        onEnd();
      }
    };
    origin = c.currentTime;
    source.start(origin, offset);
  }
  if (settings.air || text.length > 16) {
    worker = new Worker("/render.js", { type: "module" });
    worker.onmessage = (event) => start(event.data);
    worker.onerror = () => {
      if (id === generation) start(pcm(request));
    };
    worker.postMessage(request);
  } else start(pcm(request));
}

export function sidetone(down: boolean, pitch: number, at?: number) {
  if (!down && !oscillator) return;
  unlock();
  const c = context();
  const time = Math.max(at ?? 0, c.currentTime);
  if (down) {
    if (oscillator) sidetone(false, pitch, time);
    oscillator = c.createOscillator();
    oscillator.frequency.value = pitch;
    gain = c.createGain();
    gain.gain.setValueAtTime(0, time);
    gain.gain.linearRampToValueAtTime(0.16, time + 0.005);
    oscillator.connect(gain).connect(c.destination);
    oscillator.start(time);
  } else if (oscillator && gain) {
    const envelope = gain.gain;
    envelope.cancelScheduledValues(time);
    envelope.setTargetAtTime(0, time, 0.0015);
    oscillator.stop(time + 0.01);
    oscillator = undefined;
    gain = undefined;
  }
}
