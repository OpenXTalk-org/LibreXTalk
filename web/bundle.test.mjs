// Tests of the single-file build (tools/bundle.mjs) in Node.js: build it,
// then run the engine part of its script, with the engine taken from the
// base64 inside the page rather than from the .wasm file.
//
//   cargo build -p xt-wasm --profile wasm-release --target wasm32-unknown-unknown
//   node --test web/bundle.test.mjs

import { after, test } from "node:test";
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { countPictures, usedPictures } from "./pictures.mjs";
import { iconSets } from "../tools/bundler.mjs";

const bundler = fileURLToPath(new URL("../tools/bundle.mjs", import.meta.url));
const dir = mkdtempSync(join(tmpdir(), "xt-bundle-"));
after(() => rmSync(dir, { recursive: true, force: true }));
const out = join(dir, "librextalk.html");
execFileSync(process.execPath, [bundler, out], { stdio: "pipe" });
const html = readFileSync(out, "utf8");

const start = html.lastIndexOf('<script type="module">') + '<script type="module">'.length;
const script = html.slice(start, html.indexOf("</script>", start));

test("the page needs no other files", () => {
  assert.doesNotMatch(script, /^\s*import\s/m, "no imports left");
  assert.doesNotMatch(html, /<script[^>]+src=/, "no external scripts");
  // The engine is millions of characters: a pattern that long, tried as one,
  // runs out of stack, so its ends are found and the start is checked.
  const opening = 'const XT_WASM_BASE64 = "';
  const from = script.indexOf(opening) + opening.length;
  const length = script.indexOf('"', from) - from;
  assert.ok(from > opening.length && length > 1000, "the engine is inside");
  assert.match(script.slice(from, from + 1000), /^[A-Za-z0-9+/]+$/);
});

test("the engine inside the page runs scripts", async () => {
  // Everything before the page's own code: the base64 engine and the
  // inlined modules. Export what the test needs and import it as a module.
  const enginepart = script.slice(0, script.indexOf("// ----- web/index.html -----"));
  const source = `${enginepart}\nexport { XtEngine, XT_WASM_BASE64 };`;
  const mod = await import(`data:text/javascript;base64,${Buffer.from(source).toString("base64")}`);
  const bytes = Uint8Array.from(atob(mod.XT_WASM_BASE64), (c) => c.charCodeAt(0));
  const engine = await mod.XtEngine.instantiate(bytes);
  const out = [];
  await engine.runScript('put "from the single file"\nput 6 * 7', { message: (t) => out.push(t) });
  assert.deepEqual(out, ["from the single file", "42"]);
});

test("the build's label goes in the screen's corner, escaped", () => {
  // WEB-2: next to whether the engine runs.
  const labelled = join(dir, "labelled.html");
  execFileSync(process.execPath, [bundler, labelled], {
    stdio: "pipe",
    env: { ...process.env, XT_BUILD_LABEL: "test build <abc1234>" },
  });
  const page = readFileSync(labelled, "utf8");
  assert.match(page, /<div id="engine-state"[^>]*>libreXTalk<span id="build-label"> test build &lt;abc1234&gt;<\/span> <span id="status">/);
});

test("a standalone carries only the pictures its stack uses", () => {
  // PIC-2
  const pack = readFileSync(fileURLToPath(new URL("./pictures/metacard.tsv", import.meta.url)), "utf8");
  assert.equal(countPictures(pack), 665);
  const kept = (text) =>
    usedPictures(pack, text).split("\n").filter((l) => l && !l.startsWith("#")).map((l) => l.split("\t").slice(0, 2).join(" "));
  assert.equal(usedPictures(pack, '<xt-button id="301" rect="1,2,3,4"></xt-button>\nput the icon of me'), "");
  assert.deepEqual(kept('<xt-button icon="301" hovericon="302" icongravity="5"></xt-button>\n<xt-graphic backpattern="35">'), ["icon 301", "icon 302", "pattern 35"]);
  assert.deepEqual(kept('set the icon of button "B" to 303 -- an arrow\nset cursor to watch; set the cursor to 24'), ["icon 303", "cursor 24"]);
  assert.equal(kept("set the cursor to busy").length, 8);
  assert.equal(kept('set the backPattern of me to the id of image "Wall"').length, 0);
  // One worked out may be any of them.
  assert.equal(kept("set the icon of me to tIcon").length, 507);
  assert.equal(kept('put 5 into tLook["backPattern"]').length, 104);
  assert.deepEqual(kept("choose brush tool\nset the brush to 5"), ["brush 2", "brush 5", "brush 8", "brush 34"]);
  // HCI-4: a HyperCard stack's alerts; DLG-5: what its dialogs show.
  assert.deepEqual(kept('<xt-button icon="2">'), ["icon 995"]);
  assert.deepEqual(kept('answer error "No"\nask question "Who?"\nanswer "error"'), ["icon 996", "icon 998"]);
  // The license goes with them.
  assert.match(usedPictures(pack, '<xt-button icon="301">'), /^# .*Permission is hereby granted/m);
  // The page here has them all, and the template a place for some.
  assert.match(script, /const XT_PICTURES = "# MetaCard/);
  assert.ok(html.includes("__XT_PICTURES__"));
});

test("the page carries the browser tab's icon, and a stack's own page has none (STA-33)", () => {
  const png = readFileSync(new URL("./icon/favicon.png", import.meta.url)).toString("base64");
  assert.ok(readFileSync(out, "utf8").includes(`<link rel="icon" href="data:image/png;base64,${png}">`));
  assert.ok(!readFileSync(new URL("./player.html", import.meta.url), "utf8").includes('rel="icon"'));
});

const program = fileURLToPath(new URL("../apps/xt-app/target/release/xt-app", import.meta.url));
test("a Mac app's signature covers the whole bundle", { skip: process.platform !== "darwin" || !existsSync(program) }, () => {
  // STA-31: without it, macOS calls a downloaded copy damaged.
  const app = join(dir, "Tour.app");
  const path = (name) => fileURLToPath(new URL(name, import.meta.url));
  execFileSync(process.execPath, [path("../tools/standalone.mjs"), "--native", path("./tour.xtstack.html"), app], { stdio: "pipe" });
  // It exits with an error, and so throws, if anything isn't covered.
  execFileSync("codesign", ["--verify", "--deep", "--strict", app], { stdio: "pipe" });
  // STA-33: a plain icon, or one its maker gives.
  const icon = () => readFileSync(join(app, "Contents", "Resources", "icon.icns"));
  assert.deepEqual(icon(), readFileSync(path("./icon/standalone.icns")));
  assert.match(readFileSync(join(app, "Contents", "Info.plist"), "utf8"), /<key>CFBundleIconFile<\/key><string>icon<\/string>/);
  execFileSync(process.execPath, [path("../tools/standalone.mjs"), "--native", "--icon", path("./icon/librextalk.icns"), path("./tour.xtstack.html"), app], { stdio: "pipe" });
  assert.deepEqual(icon(), readFileSync(path("./icon/librextalk.icns")));
});

test("the native IDE carries the bigger icon sets with their licenses, and the page for browsers doesn't (SVI-6)", async () => {
  const sets = JSON.parse(await iconSets());
  for (const name of ["BoxIcons.tsv", "IonIcons.tsv", "MaterialIcons4.tsv", "boxicons-LICENSE.txt", "IonIconsLICENSE.txt", "MaterialIconsLICENSE.txt"]) {
    assert.ok(sets[`icons/${name}`]?.length > 500, name);
  }
  assert.ok(!readFileSync(out, "utf8").includes("const XT_ICON_SETS"));
});
