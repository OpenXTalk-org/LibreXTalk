#!/usr/bin/env node
// standalone.mjs: build a stack into a standalone web app, ONE HTML file
// holding the player page, the engine, and the stack (CLAUDE.md 5.18,
// R7). Open it in any current browser, offline, from disk or a web server.
//
//   cargo build -p xt-wasm --profile wasm-release --target wasm32-unknown-unknown
//   node tools/standalone.mjs Game.xtstack.html            writes Game.html
//   node tools/standalone.mjs Game.xtstack.html out.html
//
// The stack is a libreXTalk stack file (.xtstack.html) or a script-only
// stack (.livecodescript, .oxtscript); a binary OpenXTalk stack can be
// opened in libreXTalk and saved as .xtstack.html first.

import { readFile, writeFile } from "node:fs/promises";
import { basename, resolve } from "node:path";
import { buildPage } from "./bundler.mjs";

const [input, output] = process.argv.slice(2);
if (!input) {
  console.error("Usage: node tools/standalone.mjs <stack.xtstack.html> [out.html]");
  process.exit(2);
}
const bytes = await readFile(resolve(input));
let text;
try {
  text = new TextDecoder("utf-8", { fatal: true }).decode(bytes);
} catch {
  console.error(`${input} isn't a text stack file. Open it in libreXTalk and save it as .xtstack.html first.`);
  process.exit(1);
}
const name = basename(input);
const out = resolve(output ?? name.replace(/(\.xtstack)?\.html$|\.(livecodescript|oxtscript)$/i, "") + ".html");
const html = await buildPage("web/player.html", { XT_STACK_NAME: name, XT_STACK_TEXT: text });
await writeFile(out, html);
console.log(`Wrote ${out} (${Math.round(html.length / 1024)} KB): ${name} as a standalone. Open it in a browser.`);
