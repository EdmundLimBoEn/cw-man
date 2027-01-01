import type { Settings } from "./engine";
export interface Context {
  settings: Settings;
  progress: object;
  level: number;
  save(): void;
  navigate(page: "trainer" | "qso" | "settings"): void;
}
