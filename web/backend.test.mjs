// Tests of the HTML5 backend's logic in Node.js: views from the real
// WebAssembly engine turned into element descriptions, and events sent
// back. Build the engine first (see web/test.mjs).

import { test } from "node:test";
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { XtEngine } from "../crates/xt-wasm/js/xt.mjs";
import { describe as describeView, parseRect, cssColor } from "./backend.mjs";

const wasmBytes = await readFile(
  process.env.XT_WASM ??
    fileURLToPath(new URL("../target/wasm32-unknown-unknown/wasm-release/xt_wasm.wasm", import.meta.url)),
);

async function engineWith(script) {
  const e = await XtEngine.instantiate(wasmBytes);
  const out = [];
  await e.runScript(script, { message: (t) => out.push(t) });
  return { e, out };
}

test("a card's parts become element descriptions", async () => {
  const { e } = await engineWith(`
set the rect of this stack to "0,0,400,300"
create button "Go"
set the rect of button "Go" to "10,20,110,44"
create button "Agree"
set the style of button "Agree" to "checkbox"
set the hilite of button "Agree" to true
create field "Notes"
put "hello" into field "Notes"
set the lockText of field "Notes" to true
create scrollbar "Level"
set the thumbPosition of scrollbar "Level" to 40
create graphic "Dot"
set the style of graphic "Dot" to "oval"
set the backColor of graphic "Dot" to "255,0,0"
set the visible of graphic "Dot" to false
`);
  const { card, parts } = describeView(e.view());
  assert.equal(card.width, 400);
  assert.equal(card.height, 300);
  const byName = Object.fromEntries(parts.map((p) => [p.name, p]));
  assert.deepEqual(byName.Go.box, { left: 10, top: 20, width: 100, height: 24 });
  assert.equal(byName.Go.tag, "button");
  assert.equal(byName.Go.label, "Go");
  assert.equal(byName.Agree.tag, "label");
  assert.equal(byName.Agree.input, "checkbox");
  assert.equal(byName.Agree.checked, true);
  assert.equal(byName.Notes.tag, "textarea");
  assert.equal(byName.Notes.text, "hello");
  assert.equal(byName.Notes.readOnly, true);
  assert.equal(byName.Level.tag, "input");
  assert.equal(byName.Level.value, 40);
  assert.equal(byName.Level.vertical, true);
  assert.equal(byName.Dot.style.borderRadius, "50%");
  assert.equal(byName.Dot.style.background, "rgb(255 0 0 / 1)");
  assert.equal(byName.Dot.visible, false);
});

test("a group holds its parts, placed relative to it", async () => {
  const { e } = await engineWith(`
create group "Box"
set the rect of group "Box" to "50,50,250,150"
create button "Inside" in group "Box"
set the rect of button "Inside" of group "Box" to "60,70,160,94"
`);
  const { parts } = describeView(e.view());
  assert.equal(parts.length, 1);
  assert.equal(parts[0].kind, "group");
  assert.deepEqual(parts[0].children[0].box, { left: 10, top: 20, width: 100, height: 24 });
});

test("background parts come first, behind the card's", async () => {
  const { e } = await engineWith(`
create button "Front"
create button "Back" in this background
`);
  const names = describeView(e.view()).parts.map((p) => p.name);
  assert.deepEqual(names, ["Back", "Front"]);
});

test("a click is a mouseUp sent to the part", async () => {
  const { e } = await engineWith(`
create button "Count"
set the script of button "Count" to "on mouseUp; put the name of the target; pass mouseUp; end mouseUp"
set the script of this card to "on mouseUp; put card; end mouseUp"
`);
  const ref = describeView(e.view()).parts[0].ref;
  const out = [];
  await e.sendEvent(ref, "mouseUp", { message: (t) => out.push(t) });
  // The click goes through the message path: the button, then the card.
  assert.deepEqual(out, ["Count", "card"]);
});

test("typing into a field changes its text in the engine", async () => {
  const { e } = await engineWith('create field "Notes"');
  const ref = describeView(e.view()).parts[0].ref;
  e.setProperty(ref, "text", "typed");
  const out = [];
  await e.runScript('put field "Notes"', { message: (t) => out.push(t) });
  assert.deepEqual(out, ["typed"]);
  assert.equal(describeView(e.view()).parts[0].text, "typed");
});

test("going to another card shows that card", async () => {
  const { e } = await engineWith(`
create button "On one"
create card "Two"
create button "On two"
`);
  assert.deepEqual(describeView(e.view()).parts.map((p) => p.name), ["On two"]);
  await e.runScript("go card 1", {});
  assert.deepEqual(describeView(e.view()).parts.map((p) => p.name), ["On one"]);
});

test("rects and colors convert safely", () => {
  assert.deepEqual(parseRect("1,2,11,22"), { left: 1, top: 2, width: 10, height: 20 });
  assert.deepEqual(parseRect("bad"), { left: 0, top: 0, width: 0, height: 0 });
  assert.equal(cssColor("#ff0000"), "#ff0000");
  assert.equal(cssColor("light steel blue"), "lightsteelblue");
  assert.equal(cssColor("0,128,255,128"), `rgb(0 128 255 / ${128 / 255})`);
  assert.equal(cssColor("url(evil)"), "");
  assert.equal(cssColor(""), "");
});
