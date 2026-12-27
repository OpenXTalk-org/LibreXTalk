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

import { mkdir, writeFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import { at, idePage } from "./bundler.mjs";
import { buildPage as dictionaryPage, readEntries } from "./dictionary.mjs";
import { databaseScript } from "./database.mjs";
import { buildPage as guidePage } from "./guide.mjs";
import { bankScript, synthScript } from "./synth.mjs";

const out = resolve(process.argv[2] ?? at("target/web/librextalk.html"));
let html = await idePage();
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
// And the user guide's, which Help > User Guide shows (GDE-2).
await writeFile(resolve(dirname(out), "guide.html"), guidePage());
// The instruments the page loads when a stack first plays one (SBK-14).
await writeFile(resolve(dirname(out), "xt-synth.js"), await synthScript());
// And the player for sound banks (SBK-2).
const banks = await bankScript();
if (banks) await writeFile(resolve(dirname(out), "xt-soundbank.js"), banks);
else console.log("Without sound banks: build xt-synth first to have them (tools/synth.mjs).");
// SQLite, which the page loads when a stack opens a database (DB-6).
const database = await databaseScript();
if (database) await writeFile(resolve(dirname(out), "xt-database.js"), database);
else console.log("Without databases: build xt-database-web first to have them (tools/database.mjs).");
console.log(`Wrote ${out} (${Math.round(html.length / 1024)} KB). Open it from disk; no server needed.`);
