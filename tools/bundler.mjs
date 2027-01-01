// bundler.mjs: turn one of libreXTalk's web pages into ONE self-contained
// HTML file that works when opened straight from disk, with no server.
// Used by bundle.mjs (the test page) and standalone.mjs (a stack as an app).
//
// Why: a page opened as a file (file://) may not fetch other files, so it
// can't load the .wasm or a stylesheet, and Chrome also refuses to import
// JavaScript modules from files. Neither rule stops WebAssembly itself from
// running, so the engine goes into the page as base64 text, stylesheets
// are inlined, and the JavaScript modules are inlined into the page's own
// script.

import { readdir, readFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

export const root = resolve(fileURLToPath(new URL("..", import.meta.url)));
export const at = (p) => resolve(root, p);

// The modules the pages import, in an order where each comes after what it
// uses. They are written as plain modules, so inlining them only means
// dropping their `import` lines and the word `export`.
export const MODULES = [
  "crates/xt-wasm/js/xt.mjs",
  "web/library.mjs",
  "web/pictures.mjs",
  "web/picture-urls.mjs",
  "web/loaded-fonts.mjs",
  "web/timer.mjs",
  "web/dates.mjs",
  "web/recording.mjs",
  "web/midi.mjs",
  "web/speech.mjs",
  "web/fetch.mjs",
  "web/database.mjs",
  "web/music.mjs",
  "web/host.mjs",
  "web/ui.mjs",
  "web/fonts.mjs",
  "web/pdf.mjs",
  "web/backend.mjs",
  "web/native.mjs",
  "web/screen.mjs",
];

/** MetaCard's icons, patterns, and cursors (PIC-1). */
export const PICTURES = "web/pictures/metacard.tsv";
/** Our icons for HyperCard's built-in ones (HCI-1). */
const HYPERCARD_ICONS = "web/pictures/hypercard.tsv";

const IMPORT = /^import\s.*?from\s+["'][^"']+["'];?\s*$/gm;

function inline(path, text) {
  const body = text.replace(IMPORT, "").replace(/^export\s+(?=(class|function|const|let|async)\b)/gm, "");
  if (/^\s*(import|export)\b/m.test(body)) {
    throw new Error(`${path}: an import or export this bundler can't inline`);
  }
  return `// ----- ${path} -----\n${body}`;
}

/** Top-level names a module declares, to catch two modules using one. */
function topLevelNames(text) {
  const names = [];
  for (const m of text.matchAll(/^(?:export\s+)?(?:async\s+)?(?:class|function|const|let)\s+([A-Za-z_$][\w$]*)/gm)) {
    names.push(m[1]);
  }
  return names;
}

/** The engine, built with the wasm-release profile. */
export async function engineBytes() {
  return readFile(at("target/wasm32-unknown-unknown/wasm-release/xt_wasm.wasm")).catch(() => {
    throw new Error(
      "Build the engine first: cargo build -p xt-wasm --profile wasm-release --target wasm32-unknown-unknown",
    );
  });
}

/**
 * One file from the page at `pagePath`: its stylesheets inlined, the
 * modules inlined into its module script, and `globals` (name to string)
 * declared first, with the engine as XT_WASM_BASE64. With `engine: false`
 * the engine is the placeholder "__XT_WASM__", for a template that a page
 * fills in with its own copy (STA-2).
 */
export async function buildPage(pagePath, globals = {}, { engine = true } = {}) {
  let page = await readFile(at(pagePath), "utf8");
  // Stylesheets next to the page become <style> elements.
  for (const m of [...page.matchAll(/<link rel="stylesheet" href="([^"]+)">/g)]) {
    const css = await readFile(resolve(dirname(at(pagePath)), m[1]), "utf8");
    if (/<\/style/i.test(css)) throw new Error(`${m[1]} contains </style`);
    page = page.replace(m[0], `<style>\n${css}</style>`);
  }
  // The browser tab's icon (STA-33) goes inside too.
  for (const m of [...page.matchAll(/<link rel="icon" href="([^":]+\.png)">/g)]) {
    const png = await readFile(resolve(dirname(at(pagePath)), m[1]), "base64");
    page = page.replace(m[0], `<link rel="icon" href="data:image/png;base64,${png}">`);
  }
  // The page's own module script: the last <script type="module"> block.
  const open = page.lastIndexOf('<script type="module">');
  const close = page.indexOf("</script>", open);
  if (open < 0 || close < 0) throw new Error(`${pagePath} has no module script`);
  const pageScript = page.slice(open + '<script type="module">'.length, close);

  const seen = new Map();
  const parts = [];
  for (const path of MODULES) {
    const text = await readFile(at(path), "utf8");
    for (const name of topLevelNames(text)) {
      if (seen.has(name)) throw new Error(`${path} and ${seen.get(name)} both declare ${name}`);
      seen.set(name, path);
    }
    parts.push(inline(path, text));
  }
  for (const name of topLevelNames(pageScript)) {
    if (seen.has(name)) throw new Error(`${pagePath} and ${seen.get(name)} both declare ${name}`);
  }
  const wasm = engine ? (await engineBytes()).toString("base64") : "__XT_WASM__";
  const declarations = Object.entries({ XT_WASM_BASE64: wasm, ...globals }).map(
    // `<` as \u003c, so text such as a stack file's own "</script" can't
    // end this script.
    ([name, value]) => `const ${name} = ${JSON.stringify(value).replaceAll("<", "\\u003c")};`,
  );
  const script = [
    "// Built by libreXTalk's bundler: the engine and the page in one file.",
    ...declarations,
    ...parts,
    `// ----- ${pagePath} -----`,
    pageScript.replace(IMPORT, ""),
  ].join("\n");
  // Text inside a <script> element ends at the first "</script", so none of
  // the inlined code may contain one.
  if (/<\/script/i.test(script)) throw new Error("The inlined code contains </script");
  return page.slice(0, open) + '<script type="module">\n' + script + "\n" + page.slice(close);
}

/**
 * The development page (web/index.html) as one file, with what it opens
 * carried inside: the standalone player template (STA-2), the Tour, the
 * Tools and Color Swatches palettes, and the Menubar stack. `extra` adds more globals, such as
 * the dictionary's page for the native IDE (IDE-1, STA-19).
 */
export async function idePage(extra = {}) {
  // The standalone player, without its engine (the page fills in its own),
  // so the File menu can build one offline (STA-2).
  const player = await buildPage(
    "web/player.html",
    { XT_STACK_NAME: "__XT_STACK_NAME__", XT_STACK_TEXT: "__XT_STACK_TEXT__", XT_PICTURES: "__XT_PICTURES__", XT_DATABASE_TEXT: "__XT_DATABASE__", XT_SYNTH_TEXT: "__XT_SYNTH__", XT_BANK_TEXT: "__XT_BANK__" },
    { engine: false },
  );
  const text = (path) => readFile(at(path), "utf8");
  return buildPage("web/index.html", {
    XT_PLAYER_TEMPLATE: player,
    XT_TOUR_TEXT: await text("web/tour.xtstack.html"),
    XT_TOOLS_TEXT: await text("web/tools.xtstack.html"),
    XT_SWATCHES_TEXT: await text("web/swatches.xtstack.html"),
    XT_MENUBAR_TEXT: await text("web/menubar.xtstack.html"),
    // IDE-20: the IDE's other palettes, named in web/ide/index.txt.
    XT_IDE_STACKS: await folder(text, "ide"),
    // SVI-3: only the small OpenXTalk icon set; the others are files.
    XT_ICONS_OXT: await text("web/icons/OpenXtalkSVGIcons.tsv"),
    // SWL-7: the palettes folder, small enough to carry whole, as JSON
    // (path: text), since the bundle runs from disk with nothing beside it.
    XT_PALETTES: await palettes(text),
    // PIC-1: the pictures stacks ask for by number, with their license.
    XT_PICTURES: await text(PICTURES),
    XT_HYPERCARD_ICONS: await text(HYPERCARD_ICONS),
    ...extra,
  });
}

/**
 * SVI-6: the bigger icon sets, with every set's license, as JSON (path:
 * text), for the native IDE, which has no files beside its page. They are
 * 3.5 MB, so the page for browsers goes without.
 */
export async function iconSets() {
  const files = {};
  for (const name of (await readdir(at("web/icons"))).sort()) {
    if (name === "OpenXtalkSVGIcons.tsv" || !/\.(tsv|txt)$/.test(name)) continue;
    files[`icons/${name}`] = await readFile(at(`web/icons/${name}`), "utf8");
  }
  return JSON.stringify(files);
}

/** SWL-7: `palettes/index.txt` and the files it names, as JSON. */
async function palettes(text) {
  return folder(text, "palettes", true);
}

/**
 * The files a folder of web/ names in its index.txt, as JSON (path: text),
 * the index too when `withIndex`. Lines starting with # are comments.
 */
async function folder(text, name, withIndex = false) {
  const index = await text(`web/${name}/index.txt`);
  const files = withIndex ? { [`${name}/index.txt`]: index } : {};
  for (const line of index.split("\n").map((l) => l.trim())) {
    if (!line || line.startsWith("#")) continue;
    files[`${name}/${line}`] = await text(`web/${name}/${line}`);
  }
  return JSON.stringify(files);
}
