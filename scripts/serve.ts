import { readdirSync } from "node:fs";
const assets = new Set(readdirSync("dist", { recursive: true }));
const server = Bun.serve({
  hostname: "127.0.0.1",
  port: Number(process.env.PORT ?? 4173),
  fetch(req) {
    const path = new URL(req.url).pathname.slice(1) || "index.html";
    if (!assets.has(path) || path.startsWith("_"))
      return new Response("Missing asset", { status: 404 });
    return new Response(Bun.file("dist/" + path), {
      headers: { "Cache-Control": "no-cache" },
    });
  },
});
console.log(server.url.href);
