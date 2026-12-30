import type { Context } from "./context";

export type Saved = Pick<Context, "settings" | "level" | "progress">;
const defaults: Saved = {
  settings: {
    wpm: 20,
    effective: 15,
    pitch: 600,
    spacing: 0,
    filter: 500,
    difficulty: 1,
    air: false,
    band: 20,
    tolerance: 0.5,
    mode: "straight",
    call: "K0EDL",
    name: "EDMUND",
    koch: false,
    shuffle: false,
    preset: "pota",
  },
  level: 0,
  progress: {},
};

export async function load(warn: () => void) {
  const data = structuredClone(defaults);
  let db: IDBDatabase | undefined;
  try {
    const saved = await new Promise<Saved | undefined>((resolve, reject) => {
      const opening = indexedDB.open("cw-man", 1);
      opening.onupgradeneeded = () =>
        opening.result.createObjectStore("practice");
      opening.onerror = opening.onblocked = () => reject();
      opening.onsuccess = () => {
        db = opening.result;
        db.onversionchange = () => db?.close();
        const read = db
          .transaction("practice")
          .objectStore("practice")
          .get("local");
        read.onsuccess = () => resolve(read.result);
        read.onerror = () => reject();
      };
    });
    if (saved) {
      Object.assign(data.settings, saved.settings);
      data.level = saved.level;
      data.progress = saved.progress;
    }
  } catch {
    warn();
  }
  function save({ settings, level, progress }: Saved) {
    if (!db) return;
    try {
      const tx = db.transaction("practice", "readwrite");
      tx.onabort = warn;
      tx.objectStore("practice").put({ settings, level, progress }, "local");
    } catch {
      warn();
    }
  }
  return { data, save };
}
