// Minimal static file server for the preview page, used only by the local
// smoke/parity tests. Serves the web/ directory with correct MIME types,
// including application/wasm, and can mount it under a subpath to prove
// subpath hosting works.

import { createServer } from "node:http";
import { readFile } from "node:fs/promises";
import { extname, join, normalize, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = resolve(fileURLToPath(new URL("..", import.meta.url)), "web");

const MIME = {
  ".html": "text/html; charset=utf-8",
  ".css": "text/css; charset=utf-8",
  ".js": "text/javascript; charset=utf-8",
  ".mjs": "text/javascript; charset=utf-8",
  ".wasm": "application/wasm",
  ".svg": "image/svg+xml",
  ".json": "application/json",
};

export async function startServer({ mountPath = "/" } = {}) {
  const server = createServer(async (req, res) => {
    try {
      const url = new URL(req.url, "http://localhost");
      let pathname = decodeURIComponent(url.pathname);
      if (mountPath !== "/") {
        if (!pathname.startsWith(mountPath)) {
          res.writeHead(404);
          res.end("not found");
          return;
        }
        pathname = pathname.slice(mountPath.length) || "/";
      }
      if (pathname === "/") pathname = "/index.html";

      const filePath = normalize(join(ROOT, pathname));
      if (!filePath.startsWith(ROOT)) {
        res.writeHead(403);
        res.end("forbidden");
        return;
      }

      const body = await readFile(filePath);
      res.writeHead(200, {
        "content-type": MIME[extname(filePath)] ?? "application/octet-stream",
        "cache-control": "no-store",
      });
      res.end(body);
    } catch {
      res.writeHead(404);
      res.end("not found");
    }
  });

  await new Promise((resolveListen) => server.listen(0, "127.0.0.1", resolveListen));
  const { port } = server.address();
  return {
    port,
    url: `http://127.0.0.1:${port}${mountPath}`,
    close: () => new Promise((resolveClose) => server.close(resolveClose)),
  };
}
