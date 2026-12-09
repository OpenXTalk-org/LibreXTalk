#!/usr/bin/env node
// bundle.mjs: build libreXTalk's test page as ONE self-contained HTML file
// that works when opened straight from disk, with no server (bundler.mjs).
//
//   cargo build -p xt-wasm --profile wasm-release --target wasm32-unknown-unknown
//   node tools/bundle.mjs            writes target/web/librextalk.html
//   node tools/bundle.mjs out.html   writes somewhere else
//
// It writes the dictionary's page, dictionary.html, beside it too.
//
// XT_BUILD_LABEL, if set, is shown next to the title, for example
// "test build 5e6f168" on the public site (.github/workflows/pages.yml).

import { mkdir, readFile, writeFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import { at, buildPage } from "./bundler.mjs";
import { buildPage as dictionaryPage, readEntries } from "./dictionary.mjs";

const out = resolve(process.argv[2] ?? at("target/web/librextalk.html"));
// The standalone player, without its engine (the page fills in its own),
// so "Standalone" in the page's stack list can build one offline (STA-2).
const player = await buildPage(
  "web/player.html",
  { XT_STACK_NAME: "__XT_STACK_NAME__", XT_STACK_TEXT: "__XT_STACK_TEXT__" },
  { engine: false },
);
// The Tour stack the page opens when it starts.
const tour = await readFile(at("web/tour.xtstack.html"), "utf8");
// The Tools palette its Tools button opens.
const tools = await readFile(at("web/tools.xtstack.html"), "utf8");
const menubar = await readFile(at("web/menubar.xtstack.html"), "utf8");
let html = await buildPage("web/index.html", { XT_PLAYER_TEMPLATE: player, XT_TOUR_TEXT: tour, XT_TOOLS_TEXT: tools, XT_MENUBAR_TEXT: menubar });
const label = process.env.XT_BUILD_LABEL?.trim();
if (label) {
  const escaped = label.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");
  // In the screen's corner, with whether the engine runs (WEB-2).
  html = html.replace('<span id="build-label"></span>', `<span id="build-label"> ${escaped}</span>`);
}
await mkdir(dirname(out), { recursive: true });
await writeFile(out, html);
// The dictionary's page beside it, which Help > Dictionary shows (IDE-1).
await writeFile(resolve(dirname(out), "dictionary.html"), dictionaryPage(readEntries()));
console.log(`Wrote ${out} (${Math.round(html.length / 1024)} KB). Open it from disk; no server needed.`);
