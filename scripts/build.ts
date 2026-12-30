import { copyFile, mkdir, readdir, rm } from "node:fs/promises";
import { createHash } from "node:crypto";

await rm("dist", { recursive: true, force: true });
await mkdir("dist");
const build = await Bun.build({
  entrypoints: ["web/src/main.ts", "web/src/render.ts", "web/src/style.css"],
  outdir: "dist",
  minify: true,
  target: "browser",
});
if (!build.success)
  throw new AggregateError(build.logs, "Browser build failed");
await copyFile(
  "target/wasm32-unknown-unknown/release/cw_man_core.wasm",
  "dist/core.wasm",
);
for (const file of await readdir("web/public"))
  await copyFile("web/public/" + file, "dist/" + file);
const files = (await readdir("dist"))
  .filter((name) => !name.startsWith("_"))
  .sort();
const hash = createHash("sha256");
for (const file of files)
  hash.update(file).update(await Bun.file("dist/" + file).bytes());
const worker = await Bun.file("web/sw.js").text();
hash.update(worker);
await Bun.write(
  "dist/sw.js",
  worker
    .replace("__VERSION__", hash.digest("hex").slice(0, 16))
    .replace(
      "__FILES__",
      JSON.stringify(["/", ...files.map((file) => "/" + file)]),
    ),
);
