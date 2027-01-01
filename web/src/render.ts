import { init, pcm } from "./engine";

self.onmessage = async (event) => {
  await init();
  const samples = pcm(event.data);
  self.postMessage(samples, { transfer: [samples.buffer] });
};
