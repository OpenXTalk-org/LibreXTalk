#!/usr/bin/env node
// serve.mjs: a small web server for trying libreXTalk in a browser.
//
//   node tools/serve.mjs            then open http://127.0.0.1:8000/web/
//   node tools/serve.mjs 9000       on another port
//
// Browsers refuse to load WebAssembly from a page opened as a file, so the
// browser host page needs a server. This one serves the project folder to
// this computer only (127.0.0.1), with no dependencies.

import { createServer } from "node:http";
import { readFile, stat } from "node:fs/promises";
import { extname, join, normalize, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";
import { bankScript, synthScript } from "./synth.mjs";
import { databaseScript } from "./database.mjs";
import { buildPage as dictionaryPage, readEntries } from "./dictionary.mjs";
import { buildPage as guidePage } from "./guide.mjs";

const root = resolve(fileURLToPath(new URL("..", import.meta.url)));
const port = Number(process.argv[2] ?? 8000);

const TYPES = {
  ".html": "text/html; charset=utf-8",
  ".mjs": "text/javascript; charset=utf-8",
  ".js": "text/javascript; charset=utf-8",
  ".css": "text/css; charset=utf-8",
  ".json": "application/json; charset=utf-8",
  ".wasm": "application/wasm",
  ".svg": "image/svg+xml",
  ".png": "image/png",
};

const server = createServer(async (req, res) => {
  try {
    const url = new URL(req.url ?? "/", "http://localhost");
    // The dictionary's page beside the IDE's (IDE-1), made from the entries
    // as they are now, as the published site has it beside its page.
    if (url.pathname === "/web/dictionary.html") {
      res.writeHead(200, { "Content-Type": TYPES[".html"], "Cache-Control": "no-store" });
      res.end(dictionaryPage(readEntries()));
      return;
    }
    // The user guide's page beside it (GDE-2), from the chapters as they are.
    if (url.pathname === "/web/guide.html") {
      res.writeHead(200, { "Content-Type": TYPES[".html"], "Cache-Control": "no-store" });
      res.end(guidePage());
      return;
    }
    // SQLite for the page (DB-6), as the published site has it beside its page.
    if (url.pathname === "/web/xt-database.js") {
      const script = await databaseScript();
      res.writeHead(script ? 200 : 404, { "Content-Type": TYPES[".mjs"], "Cache-Control": "no-store" });
      res.end(script ?? "Build xt-database-web first (tools/database.mjs)");
      return;
    }
    // The instruments (SBK-14), the same way.
    if (url.pathname === "/web/xt-synth.js") {
      res.writeHead(200, { "Content-Type": TYPES[".mjs"], "Cache-Control": "no-store" });
      res.end(await synthScript());
      return;
    }
    if (url.pathname === "/web/xt-soundbank.js") {
      const script = await bankScript();
      res.writeHead(script ? 200 : 404, { "Content-Type": TYPES[".mjs"], "Cache-Control": "no-store" });
      res.end(script ?? "Build xt-synth first (tools/synth.mjs)");
      return;
    }
    let path = normalize(join(root, decodeURIComponent(url.pathname)));
    // Never serve anything outside the project folder.
    if (path !== root && !path.startsWith(root + sep)) {
      res.writeHead(403).end("Forbidden");
      return;
    }
    if ((await stat(path)).isDirectory()) path = join(path, "index.html");
    const body = await readFile(path);
    res.writeHead(200, {
      "Content-Type": TYPES[extname(path)] ?? "application/octet-stream",
      "Cache-Control": "no-store",
    });
    res.end(body);
  } catch {
    res.writeHead(404, { "Content-Type": "text/plain" }).end("Not found");
  }
});

server.listen(port, "127.0.0.1", () => {
  console.log(`libreXTalk: http://127.0.0.1:${port}/web/  (Ctrl-C stops)`);
});
