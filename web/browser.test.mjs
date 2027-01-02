// Browser tests that really click: headless Chrome, driven through the
// DevTools Protocol (tools/cdp.mjs), on the single-file page opened from
// disk. Each test gives the page its own script and runs it (`#autorun`).
//
//   cargo build -p xt-wasm --profile wasm-release --target wasm32-unknown-unknown
//   node --test web/browser.test.mjs
//
// Without Chrome the tests are skipped, unless REQUIRE_CHROME is set (CI).

import { testFont } from "./test-font.mjs";
import { test, after, afterEach } from "node:test";
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { crc32, deflateSync, inflateSync } from "node:zlib";
import { Browser, findChrome } from "../tools/cdp.mjs";
import { buildPage, readEntries } from "../tools/dictionary.mjs";

const chrome = findChrome();
if (!chrome && process.env.REQUIRE_CHROME) throw new Error("Chrome is required (REQUIRE_CHROME is set)");
const skip = chrome ? false : "no Chrome found; set CHROME to run browser tests";

const dir = mkdtempSync(join(tmpdir(), "xt-browser-"));
let pageHtml = "";
let browser = null;
if (!skip) {
  const bundle = join(dir, "page.html");
  execFileSync(process.execPath, [fileURLToPath(new URL("../tools/bundle.mjs", import.meta.url)), bundle], { stdio: "pipe" });
  pageHtml = readFileSync(bundle, "utf8");
  browser = await Browser.launch({ chrome });
}
after(async () => {
  await browser?.close();
  // A run writes most of a gigabyte of pages.
  rmSync(dir, { recursive: true, force: true });
});

// Left open, the pages of all the tests took 16 GB, and GitHub stopped the
// computer they ran on (2027-01-01).
afterEach(() => browser?.closePages());

let count = 0;
/** A page file that runs `script` at once (`#autorun`), and its address. */
function autorunPage(script) {
  if (/<\/script/i.test(script)) throw new Error("a test script can't hold </script");
  const end = pageHtml.lastIndexOf("</body>");
  const html = `${pageHtml.slice(0, end)}<script type="text/x-xtalk" id="xt-autorun">${script}</script>\n${pageHtml.slice(end)}`;
  const file = join(dir, `t${++count}.html`);
  writeFileSync(file, html);
  return `${pathToFileURL(file).href}#autorun`;
}

/**
 * Open the page with `script` in a `<script type="text/x-xtalk"
 * id="xt-autorun">`, which `#autorun` runs at once, and wait for it.
 */
async function pageWith(script) {
  const page = await browser.open(autorunPage(script));
  await page.waitFor(`/finished|error|modal/.test(document.getElementById("status").dataset.run ?? "")`, {
    what: "the script to finish",
  });
  return page;
}

// What `put` showed (MSG-3: the Message Box palette shows only the last;
// the page keeps them all in `xtUi.puts`).
const messages = (page) => page.eval(`[...(window.xtUi?.puts ?? [])]`);
// The page's Console: notes, errors, warnings.
const consoleLines = (page) => page.eval(`[...document.querySelectorAll("#console .message")].map((m) => m.textContent)`);
async function waitForMessage(page, text, timeout = 5000) {
  await page.waitFor(
    `(window.xtUi?.puts ?? []).some((m) => m === ${JSON.stringify(text)})`,
    { what: `the message "${text}"`, timeout },
  );
}

test("a right click on a graphic shows and hides its editing handles (GRC-33)", { skip }, async () => {
  const page = await pageWith(`hide message box
create graphic "Tri"
set the style of graphic "Tri" to "polygon"
set the points of graphic "Tri" to "60,40" & return & "160,40" & return & "110,120"
set the filled of graphic "Tri" to true
choose pointer tool
put "ready"`);
  await waitForMessage(page, "ready");
  const pick = async (label) => {
    const { x, y } = await page.eval(`(() => { const r = document.querySelector('[data-name="Tri"]').getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + 20 }; })()`);
    for (const type of ["mousePressed", "mouseReleased"]) await page.send("Input.dispatchMouseEvent", { type, x, y, button: "right", clickCount: 1 });
    await page.waitFor(`[...document.querySelectorAll(".xt-menu-label")].some((i) => i.textContent === "${label}")`, { what: "the menu" });
    await page.click({ selector: ".xt-menu-item", text: label });
  };
  const handles = `document.querySelectorAll(".xt-point").length`;
  await pick("Edit Points");
  await page.waitFor(`${handles} === 3`, { what: "a handle at each point" });
  await pick("Edit Points");
  await page.waitFor(`${handles} === 0`, { what: "no handles" });
});

test("a tool tip shows once the mouse has rested for the toolTipDelay (TIP-2)", { skip }, async () => {
  const page = await pageWith(`hide message box
set the toolTipDelay to 150
create button "Tip"
set the toolTip of button "Tip" to "First" & return & "Second"
set the topLeft of button "Tip" to 60,60
put "ready"`);
  await waitForMessage(page, "ready");
  const move = (x, y) => page.send("Input.dispatchMouseEvent", { type: "mouseMoved", x, y });
  const { x, y } = await page.eval(`(() => { const r = document.querySelector('[data-name="Tip"]').getBoundingClientRect(); return { x: r.left + 10, y: r.top + 8 }; })()`);
  const shown = `document.querySelector(".xt-tool-tip")?.textContent ?? ""`;
  await move(x, y);
  assert.equal(await page.eval(shown), "", "not at once");
  await page.waitFor(`${shown} === "First\\nSecond"`, { what: "the tool tip" });
  // It stays on the same control, and goes with the mouse.
  await move(x + 5, y);
  assert.notEqual(await page.eval(shown), "");
  await move(x - 60, y - 40);
  await page.waitFor(`${shown} === ""`, { what: "no tool tip" });
});

test("a graphic that isn't antialiased has no smooth edges (GRC-34)", { skip }, async () => {
  const make = (name, smooth, left) => `create graphic "${name}"
set the style of graphic "${name}" to "oval"
set the lineSize of graphic "${name}" to 0
set the backColor of graphic "${name}" to "0,0,0"
set the antialiased of graphic "${name}" to ${smooth}
set the rect of graphic "${name}" to ${left},40,${left + 60},100
`;
  const page = await pageWith(`set the backColor of this card to "255,255,255"
${make("Rough", false, 20)}${make("Smooth", true, 120)}put "ready"`);
  await waitForMessage(page, "ready");
  await page.click('[aria-label="Close Message Box"]');
  const box = JSON.parse(await page.eval(`JSON.stringify(document.querySelector(".xt-top .xt-card").getBoundingClientRect())`));
  const shot = await page.send("Page.captureScreenshot", { format: "png", clip: { x: box.x, y: box.y, width: 200, height: 110, scale: 1 } });
  // How many pixels are neither the card's white nor the oval's black.
  const grays = JSON.parse(await page.eval(`new Promise((done) => { const i = new Image(); i.onload = () => { const c = document.createElement("canvas"); [c.width, c.height] = [200, 110]; const x = c.getContext("2d"); x.drawImage(i, 0, 0); const count = (left) => { const d = x.getImageData(left, 35, 70, 70).data; let gray = 0, black = 0; for (let k = 0; k < d.length; k += 4) { if (d[k] < 5) black++; else if (d[k] < 250) gray++; } return { gray, black }; }; done(JSON.stringify([count(15), count(115)])); }; i.src = "data:image/png;base64,${shot.data}"; })`));
  const [rough, smooth] = grays;
  assert.ok(rough.black > 2000 && smooth.black > 2000, JSON.stringify(grays));
  assert.equal(rough.gray, 0, JSON.stringify(grays));
  assert.ok(smooth.gray > 50, JSON.stringify(grays));
});

test("Alt and a button's mnemonic click it, but not on a Mac (BTN-24)", { skip }, async () => {
  const page = await pageWith(`create button "Save it"
set the mnemonic of button "Save it" to 3
set the script of button "Save it" to "on mouseUp" & return & "global gTimes" & return & "add 1 to gTimes" & return & "set the label of me to" && quote & "Save it" & quote && "& gTimes" & return & "put gTimes" & return & "end mouseUp"
create field "F"
set the rect of field "F" to 10,100,200,160
put "ready"`);
  await waitForMessage(page, "ready");
  // The page asks for the system each time, so a test can say which.
  const on = (system) => page.eval(`Object.defineProperty(navigator, "platform", { value: "${system}", configurable: true }); 0`);
  const press = () => page.eval(`(() => { const f = document.querySelector('[data-name="F"]'); f.focus(); f.dispatchEvent(new KeyboardEvent("keydown", { key: "v", code: "KeyV", altKey: true, bubbles: true, cancelable: true })); })()`);
  const letter = `document.querySelector('[data-name="Save it"] u')?.textContent ?? ""`;
  await on("MacIntel");
  await press();
  assert.deepEqual(await messages(page), ["ready"]);
  await on("Win32");
  // A change to the button draws it again (BKD-8).
  await page.click('[data-name="Save it"]');
  await waitForMessage(page, "1");
  await page.waitFor(`${letter} === "v"`, { what: "the underlined letter" });
  // As long as it takes to reach for the keys.
  await new Promise((r) => setTimeout(r, 300));
  await press();
  await waitForMessage(page, "2");
});

test("the hidePalettes hides palettes while another program is in front (WIN-57)", { skip }, async () => {
  const page = await pageWith(`create stack "Pal"
set the style of stack "Pal" to "palette"
go stack "Pal"
set the hidePalettes to true
put "ready"`);
  await waitForMessage(page, "ready");
  const shown = `[...document.querySelectorAll(".xt-mode-palette")].map((w) => getComputedStyle(w).visibility).filter((v) => v === "visible").length`;
  const before = await page.eval(shown);
  assert.ok(before > 0);
  await page.eval(`window.dispatchEvent(new Event("blur")); 0`);
  assert.equal(await page.eval(shown), 0);
  await page.eval(`window.dispatchEvent(new Event("focus")); 0`);
  assert.equal(await page.eval(shown), before);
});

test("a control that changes in a group is drawn again alone (BKD-8)", { skip }, async () => {
  const page = await pageWith(`create group "Outer"
create group "Inner" in group "Outer"
create button "One" in group "Inner"
set the rect of button "One" to 20,80,120,104
create button "Two" in group "Inner"
set the rect of button "Two" to 20,120,120,144
create button "Go"
set the rect of button "Go" to 200,80,260,104
set the script of button "Go" to "on mouseUp" & return & "send change to me in 400 milliseconds" & return & "end mouseUp" & return & "on change" & return & "set the label of button 1 of group 1 of group 1 to 42" & return & "end change"
put "ready"`);
  await waitForMessage(page, "ready");
  const at = (name) => page.eval(`(({ x, y, width }) => [x, y, width])(document.querySelector('[data-name="${name}"]').getBoundingClientRect())`);
  const place = await at("One");
  await page.click('[data-name="Go"]');
  // After the click's own drawing.
  await new Promise((r) => setTimeout(r, 150));
  await page.eval(`window.kept = ["Two", "Inner", "Go"].map((n) => document.querySelector('[data-name="' + n + '"]')); window.first = document.querySelector('[data-name="One"]'); 0`);
  await page.waitFor(`document.querySelector('[data-name="One"]').textContent.includes("42")`, { what: "the new label" });
  assert.deepEqual(await at("One"), place);
  assert.equal(await page.eval(`document.querySelector('[data-name="One"]') === window.first`), false);
  assert.ok(await page.eval(`window.kept.every((el) => el.isConnected)`), "only the button was drawn");
});

test("a group that moves keeps its element and everything in it (BKD-10)", { skip }, async () => {
  const page = await pageWith(`create group "G"
set the lockLoc of group "G" to true
set the rect of group "G" to 20,60,220,200
create button "In" in group "G"
set the rect of button "In" to 30,80,110,104
create button "Go"
set the rect of button "Go" to 240,80,300,104
set the script of button "Go" to "on mouseUp" & return & "send change to me in 300 milliseconds" & return & "end mouseUp" & return & "on change" & return & "set the topLeft of group 1 to 50,100" & return & "end change"
put "ready"`);
  await waitForMessage(page, "ready");
  const at = (name) => page.eval(`(({ x, y }) => [x, y])(document.querySelector('[data-name="${name}"]').getBoundingClientRect())`);
  const [x, y] = await at("In");
  await page.click('[data-name="Go"]');
  await new Promise((r) => setTimeout(r, 120));
  await page.eval(`window.kept = ["G", "In", "Go"].map((n) => document.querySelector('[data-name="' + n + '"]')); 0`);
  await page.waitFor(`document.querySelector('[data-name="In"]').getBoundingClientRect().x === ${x + 30}`, { what: "the move" });
  assert.deepEqual(await at("In"), [x + 30, y + 40]);
  assert.ok(await page.eval(`window.kept.every((el) => el.isConnected)`));
});

test("a group scrolls by script without a scrollbar, and by the wheel with one 0 wide (SCL-4, SCL-5)", { skip }, async () => {
  const page = await pageWith(`create group "G"
set the lockLoc of group "G" to true
set the rect of group "G" to 20,60,220,160
create button "Low" in group "G"
set the rect of button "Low" to 30,70,210,324
create button "B"
set the rect of button "B" to 240,80,300,104
set the script of button "B" to "on mouseUp" & return & "set the vScroll of group 1 to 50" & return & "end mouseUp"
create button "C"
set the rect of button "C" to 240,120,300,144
set the script of button "C" to "on mouseUp" & return & "set the scrollbarWidth of group 1 to 0" & return & "end mouseUp"
put "ready"`);
  await waitForMessage(page, "ready");
  const top = `document.querySelector('[data-name="G"]').scrollTop`;
  await page.click('[data-name="B"]');
  await page.waitFor(`${top} === 50`, { what: "the script's scroll" });
  await page.click('[data-name="C"]');
  await page.waitFor(`getComputedStyle(document.querySelector('[data-name="G"]')).overflowY === "scroll"`, { what: "a group the wheel scrolls" });
  const [width, inner] = await page.eval(`(({ offsetWidth, clientWidth }) => [offsetWidth, clientWidth])(document.querySelector('[data-name="G"]'))`);
  assert.equal(width, inner, "no bar takes room");
  const at = await page.eval(`(({ x, y }) => [x + 100, y + 50])(document.querySelector('[data-name="G"]').getBoundingClientRect())`);
  await page.send("Input.dispatchMouseEvent", { type: "mouseWheel", x: at[0], y: at[1], deltaX: 0, deltaY: 40 });
  await page.waitFor(`${top} > 50`, { what: "the wheel's scroll" });
});

test("an effect in a rect moves only that part of the card (VFX-16)", { skip }, async () => {
  const page = await pageWith(`create button "In"
set the rect of button "In" to 40,80,120,104
create button "Out"
set the rect of button "Out" to 240,80,300,104
set the script of button "Out" to "on mouseUp" & return & "lock screen for visual effect in rect 20,60,200,160" & return & "set the label of button 1 to 42" & return & "unlock screen with visual effect push left very slow" & return & "end mouseUp"
put "ready"`);
  await waitForMessage(page, "ready");
  const card = await page.eval(`(({ x, y }) => [x, y])(document.querySelector(".xt-top .xt-card").getBoundingClientRect())`);
  await page.click('[data-name="Out"]');
  await page.waitFor(`!!document.querySelector(".xt-effect-rect")`, { what: "the effect" });
  const stage = await page.eval(`(({ x, y, width, height }) => [x, y, width, height])(document.querySelector(".xt-effect-rect").getBoundingClientRect())`);
  assert.deepEqual(stage, [card[0] + 20, card[1] + 60, 180, 100]);
  // The card itself stands still, and is as it should be at the end.
  assert.equal(await page.eval(`document.querySelector(".xt-top .xt-card").getAnimations().length`), 0);
  assert.equal(await page.eval(`document.querySelectorAll(".xt-effect-rect > div").length`), 2);
  await page.waitFor(`!document.querySelector(".xt-effect-rect")`, { what: "its end", timeout: 8000 });
  assert.ok(await page.eval(`document.querySelector('[data-ref][data-name="In"]').textContent.includes("42")`));
});

test("a data grid's table: its header sorts, a row is chosen, neither takes the focus (DGR-10, DGR-11, DGR-15, FOC-3)", { skip }, async () => {
  const page = await pageWith(`set the stackAppearance of this stack to dark
create dataGrid "T"
put the long id of it into g
set the rect of g to 20,60,420,260
set the dgProp["style"] of g to "table"
set the dgText[true] of g to "Name" & tab & "Age" & return & "Cy" & tab & "5" & return & "ann" & tab & "34" & return & "Bob" & tab & "27"
set the script of g to "on selectionChanged; put the dgHilitedLine of me; end selectionChanged"
put "ready"`);
  await waitForMessage(page, "ready");
  const names = `[...document.querySelectorAll('[data-name="dgList"] [data-name="Name"]')].filter((e) => e.offsetParent).sort((a, b) => a.getBoundingClientRect().y - b.getBoundingClientRect().y).map((e) => e.value).join()`;
  await page.waitFor(`${names} === "Cy,ann,Bob"`, { what: "the rows" });
  await page.click('[data-name="xtHeader"] [data-name="Name"]');
  await page.waitFor(`${names} === "ann,Bob,Cy"`, { what: "the sort" });
  await page.click('[data-name="dgList"] [data-name="Age"]');
  await page.waitFor(`(window.xtUi?.puts ?? []).some((m) => /^[123]$/.test(m))`, { what: "selectionChanged" });
  assert.equal(await page.eval(`document.activeElement?.matches("textarea[data-no-keys]") ?? false`), false);
  // Light text on a dark header, as the stack is dark.
  const light = await page.eval(`getComputedStyle(document.querySelector('[data-name="xtHeader"] [data-name="Name"]')).color`);
  assert.ok(Math.min(...light.match(/\d+/g).slice(0, 3).map(Number)) > 200, light);
});

test("a data grid's rows are dragged by their handles, and it scrolls at its edge (DGR-20)", { skip }, async () => {
  const page = await pageWith(`create dataGrid "T"
set the rect of dataGrid "T" to 20,20,260,140
set the dgProp["style"] of dataGrid "T" to "table"
repeat with i = 1 to 30
  put return & "Row" && i after tText
end repeat
set the dgText[true] of dataGrid "T" to "Name" & tText
set the script of dataGrid "T" to "on EditModeReorderCompleted a,b,c" & return & "put a,b,c" & return & "end EditModeReorderCompleted"
set the dgEditMode of dataGrid "T" to true
put ready
`);
  await waitForMessage(page, "ready");
  await page.click('[aria-label="Close Message Box"]');
  const move = (x, y) => page.send("Input.dispatchMouseEvent", { type: "mouseMoved", x, y, button: "left", buttons: 1 });
  // The handles in view, from the top: a little under the header is the first.
  const handles = `[...document.querySelectorAll('.xt-top [data-name="dgReorder"]')].filter((e) => e.offsetParent && getComputedStyle(e).visibility !== "hidden").map((e) => { const r = e.getBoundingClientRect(); return [r.left + r.width / 2, r.top + r.height / 2]; }).sort((a, b) => a[1] - b[1])`;
  await page.waitFor(`(${handles}).length >= 4`, { what: "the handles" });
  await photograph(page, "grid-handles");
  const [x, y] = (await page.eval(handles))[0];
  await page.send("Input.dispatchMouseEvent", { type: "mouseMoved", x, y });
  await page.mouse("mousePressed", x, y);
  for (let i = 1; i <= 6; i++) await move(x, y + i * 7);
  await new Promise((r) => setTimeout(r, 200));
  await photograph(page, "grid-dragging");
  await page.mouse("mouseReleased", x, y + 42);
  await waitForMessage(page, "1,1,3");
  // Held under the bottom, it goes on to the last line.
  await page.mouse("mousePressed", x, y);
  await move(x, y + 60);
  await move(x, y + 130);
  await new Promise((r) => setTimeout(r, 4000));
  await page.mouse("mouseReleased", x, y + 130);
  await waitForMessage(page, "2,1,30");
});

// A form of four records, each a row with its name in a field.
const FOUR_ROWS = `hide message box
create stack "Templates"
go stack "Templates"
create group "Row"
set the lockLoc of group "Row" to true
set the rect of group "Row" to 0,0,240,32
create graphic "Background" in group "Row"
set the rect of graphic "Background" to 0,0,240,32
create field "Label" in group "Row"
set the rect of field "Label" to 6,5,140,27
set the lockText of field "Label" to true
set the script of group "Row" to "on FillInData pRecord" & return & "put pRecord[1] into field 1 of me" & return & "end FillInData" & return & "on LayoutControl pRect" & return & "set the rect of graphic 1 of me to pRect" & return & "end LayoutControl"
put the long id of group "Row" into tRow
create stack "Main"
go stack "Main"
close stack "Templates"
create dataGrid "G"
put the long id of it into g
set the rect of g to 20,20,300,220
set the dgProp["style"] of g to "form"
set the dgProp["row template"] of g to tRow
repeat with i = 1 to 4
  put "Item" && i into tData[i][1]
end repeat
set the dgData of g to tData
`;

test("the control at the left of a data grid's row brings up Delete, and a click elsewhere puts it away (DGR-22)", { skip }, async () => {
  const page = await pageWith(`${FOUR_ROWS}set the dgEditMode of g to true
put "ready"`);
  await waitForMessage(page, "ready");
  const at = (name, n = 0) => `(() => { const e = [...document.querySelectorAll('.xt-card [data-name="${name}"]')].filter((e) => e.offsetParent && getComputedStyle(e).visibility !== "hidden").map((e) => e.getBoundingClientRect()).sort((a, b) => a.top - b.top)[${n}]; return e ? [e.left + e.width / 2, e.top + e.height / 2] : null; })()`;
  const rows = `[...document.querySelectorAll('.xt-card [data-name="dgList"] [data-name="Label"]')].filter((e) => e.offsetParent && getComputedStyle(e).visibility !== "hidden").map((e) => e.value ?? e.textContent).sort().join()`;
  await page.waitFor(`${rows} === "Item 1,Item 2,Item 3,Item 4"`, { what: "the rows" });
  await photograph(page, "grid-edit-mode");
  const press = async (name, n) => {
    await page.waitFor(at(name, n), { what: name });
    const [x, y] = await page.eval(at(name, n));
    await page.mouse("mousePressed", x, y);
    await page.mouse("mouseReleased", x, y);
  };
  await press("dgActionSelect", 1);
  await page.waitFor(at("dgAction"), { what: "Delete" });
  await photograph(page, "grid-action");
  const [x, y] = await page.eval(at("dgActionSelect", 0));
  await page.mouse("mousePressed", x + 90, y);
  await page.mouse("mouseReleased", x + 90, y);
  await page.waitFor(`!${at("dgAction")}`, { what: "Delete to go" });
  await press("dgActionSelect", 1);
  await press("dgAction");
  await page.waitFor(`${rows} === "Item 1,Item 3,Item 4"`, { what: "the record to go" });
});

test("a data grid's row swiped sideways brings up Delete, and a short swipe springs back (DGR-23)", { skip }, async () => {
  const page = await pageWith(`${FOUR_ROWS}set the dgProp["enable swipe"] of g to true
dispatch "RefreshList" to g
put "ready"`);
  await waitForMessage(page, "ready");
  const at = (name, n = 0) => `(() => { const e = [...document.querySelectorAll('.xt-card [data-name="${name}"]')].filter((e) => e.offsetParent && getComputedStyle(e).visibility !== "hidden").map((e) => e.getBoundingClientRect()).sort((a, b) => a.top - b.top)[${n}]; return e ? [e.left + e.width / 2, e.top + e.height / 2] : null; })()`;
  const rows = `[...document.querySelectorAll('.xt-card [data-name="dgList"] [data-name="Label"]')].filter((e) => e.offsetParent && getComputedStyle(e).visibility !== "hidden").map((e) => e.value ?? e.textContent).sort().join()`;
  await page.waitFor(`${rows} === "Item 1,Item 2,Item 3,Item 4"`, { what: "the rows" });
  const swipe = async (n, by) => {
    const [x, y] = await page.eval(at("Label", n));
    await page.mouse("mousePressed", x, y);
    for (let i = 1; i <= 6; i++) {
      await page.send("Input.dispatchMouseEvent", { type: "mouseMoved", x: x + (by * i) / 6, y, button: "left", buttons: 1 });
      await new Promise((r) => setTimeout(r, 30));
    }
    if (by === -80) await photograph(page, "grid-swipe");
    await page.mouse("mouseReleased", x + by, y);
    return x;
  };
  const back = async (n, x) => page.waitFor(`!${at("dgAction")} && ${at("Label", n)}[0] === ${x}`, { what: "the row to go back" });
  await back(1, await swipe(1, -20));
  const x = await swipe(1, -80);
  await page.waitFor(`!!${at("dgAction")} && ${at("Label", 1)}[0] === ${x - 72}`, { what: "Delete at the right" });
  // A click on another row puts it away.
  const [ox, oy] = await page.eval(at("Label", 3));
  await page.mouse("mousePressed", ox, oy);
  await page.mouse("mouseReleased", ox, oy);
  await back(1, x);
  await swipe(2, 80);
  await page.waitFor(`!!${at("dgAction")} && ${at("Label", 2)}[0] === ${x + 72}`, { what: "Delete at the left" });
  await photograph(page, "grid-swiped-right");
  const [dx, dy] = await page.eval(at("dgAction"));
  await page.mouse("mousePressed", dx, dy);
  await page.mouse("mouseReleased", dx, dy);
  await page.waitFor(`${rows} === "Item 1,Item 2,Item 4"`, { what: "the record to go" });
});

test("a cell of a data grid's table is edited by a double-click, and a column's edge dragged (DGR-13, DGR-14)", { skip }, async () => {
  const page = await pageWith(`create dataGrid "T"
put the long id of it into g
set the rect of g to 20,60,420,260
set the dgProp["style"] of g to "table"
set the dgText[true] of g to "Name" & tab & "Age" & return & "Cy" & tab & "5" & return & "ann" & tab & "34"
set the script of g to "on CloseFieldEditor pField; put the text of pField; end CloseFieldEditor"
put "ready"`);
  await waitForMessage(page, "ready");
  const cell = (name) => `document.querySelector('[data-name="dgList"] [data-name="${name}"]')`;
  const center = (q) => page.eval(`(({ x, y, width, height }) => [x + width / 2, y + height / 2])(${q}.getBoundingClientRect())`);
  const mouse = (type, [x, y], more = {}) => page.send("Input.dispatchMouseEvent", { type, x, y, button: "left", clickCount: 1, ...more });
  const at = await center(cell("Name"));
  for (const clickCount of [1, 2]) for (const type of ["mousePressed", "mouseReleased"]) await mouse(type, at, { clickCount });
  const editor = `document.querySelector('[data-name="DataGridFieldEditor"]')`;
  await page.waitFor(`document.activeElement === ${editor} && !!${editor}`, { what: "the editor, with the focus" });
  await page.send("Input.insertText", { text: "Zoe" });
  const key = { key: "Enter", code: "Enter", windowsVirtualKeyCode: 13, text: "\r" };
  await page.send("Input.dispatchKeyEvent", { type: "keyDown", ...key });
  await page.send("Input.dispatchKeyEvent", { type: "keyUp", ...key });
  await waitForMessage(page, "Zoe");
  await page.waitFor(`!${editor} && [...document.querySelectorAll('[data-name="dgList"] [data-name="Name"]')].some((e) => e.value === "Zoe")`, { what: "the cell with its new text" });
  // The edge after Name, 30 to the right.
  const grip = await center(`document.querySelector('[data-name="xtGrip Name"]')`);
  const width = await page.eval(`${cell("Name")}.getBoundingClientRect().width`);
  await mouse("mousePressed", grip);
  for (const by of [10, 20, 30]) {
    await mouse("mouseMoved", [grip[0] + by, grip[1]], { buttons: 1 });
    await new Promise((r) => setTimeout(r, 60));
  }
  await mouse("mouseReleased", [grip[0] + 30, grip[1]]);
  await page.waitFor(`Math.abs(${cell("Name")}.getBoundingClientRect().width - ${width} - 30) <= 2`, { what: "the wider column" });
});

test("a font from a font file is drawn, measured, and let go of (FNT-9)", { skip }, async () => {
  const data = Buffer.from(testFont("Test Runes")).toString("base64");
  const page = await pageWith(`create field "F"
set the rect of field "F" to 20,80,420,140
set the textFont of field "F" to "Test Runes"
set the textSize of field "F" to 20
put "ABCDE" into field "F"
create button "B"
set the rect of button "B" to 20,160,320,190
set the textFont of button "B" to "Test Runes"
set the textSize of button "B" to 20
set the label of button "B" to "ABCDE"
create button "Stop"
set the rect of button "Stop" to 430,20,500,44
set the script of button "Stop" to "on mouseUp" & return & "stop using font file" && quote & "/runes.ttf" & quote & return & "put quote & the result & the fontFilesInUse & quote" & return & "end mouseUp"
put the formattedWidth of field "F" into tBefore
put base64Decode("${data}") into url "binfile:/runes.ttf"
start using font file "/runes.ttf"
put the result into tResult
put the formattedWidth of field "F" into tAfter
export snapshot from field "F" to file "/shot.png" as PNG
put base64Encode(url "binfile:/shot.png")
put "done [" & tResult & "]" && tBefore && tAfter && ("Test Runes" is among the lines of the fontNames)`);
  const [shot, said] = (await messages(page)).slice(-2);
  const [, result, before, after, listed] = /done \[(.*)\] (\d+) (\d+) (\w+)/.exec(said);
  assert.deepEqual([result, listed], ["", "true"]);
  // Five letters as wide as they are high, and the field's margins.
  assert.ok(after >= 100 && after <= 125 && before < 100, `${before} then ${after}`);
  const wide = (name) => page.eval(`(() => {
    const range = document.createRange();
    range.selectNodeContents(document.querySelector('[data-name="${name}"]'));
    return range.getBoundingClientRect().width;
  })()`);
  const button = await wide("B");
  assert.ok(Math.abs(button - 100) < 2, `the button's text is ${button} wide`);
  assert.equal(await page.eval(`document.fonts.size`), 1);
  // In a picture of it too, whose boxes are all ink.
  const dark = await page.eval(`(async () => {
    const png = atob(${JSON.stringify(shot.replace(/\s/g, ""))});
    const picture = await createImageBitmap(new Blob([Uint8Array.from(png, (c) => c.charCodeAt(0))]));
    const canvas = new OffscreenCanvas(picture.width, picture.height).getContext("2d");
    canvas.drawImage(picture, 0, 0);
    const pixels = canvas.getImageData(0, 0, picture.width, picture.height).data;
    let dark = 0;
    for (let i = 0; i < pixels.length; i += 4) if (pixels[i + 3] > 200 && pixels[i] < 90) dark++;
    return dark / (picture.width / 400) ** 2;
  })()`);
  assert.ok(dark > 1300, `${dark} dark pixels of 1600`);
  await page.click('[data-name="Stop"]');
  await waitForMessage(page, '""');
  assert.equal(await page.eval(`document.fonts.size`), 0);
  assert.ok((await wide("B")) < 90);
});

test("a font embedded in a stack is there while the stack is open (FNT-10)", { skip }, async () => {
  const data = Buffer.from(testFont("Test Ogham")).toString("base64");
  const page = await pageWith(`hide message box
put base64Decode("${data}") into url "binfile:/ogham.ttf"
create stack "Lang"
embed font file "/ogham.ttf" in stack "Lang"
delete file "/ogham.ttf"
save stack "Lang" as "/lang.xtstack.html"
delete stack "Lang"
put the number of lines of the fontNames into tBefore
open stack "/lang.xtstack.html"
create field "F"
set the textFont of field "F" to "Test Ogham"
set the textSize of field "F" to 20
put "ABCDE" into field "F"
put (the number of lines of the fontNames) - tBefore && the formattedWidth of field "F" into tSaid
put tSaid`);
  const [more, width] = (await messages(page)).at(-1).split(" ").map(Number);
  assert.equal(more, 1);
  assert.ok(width >= 100 && width <= 125, `${width}`);
  assert.equal(await page.eval(`document.fonts.size`), 1);
});

test("the card isn't left when the button under the pointer is drawn again (BKD-8)", { skip }, async () => {
  const page = await pageWith(`create button "B"
set the rect of button "B" to 20,80,220,140
set the script of this card to "on mouseMove x" & return & "set the label of button 1 to x" & return & "end mouseMove" & return & "on mouseLeave" & return & "if the target contains" && quote & "card id 2 of stack" & quote && "and word 1 of the target is not" && quote & "button" & quote && "then put" && quote & "left" & quote & return & "end mouseLeave"
put "ready"`);
  await waitForMessage(page, "ready");
  const r = JSON.parse(await page.eval(`JSON.stringify(document.querySelector('[data-name="B"]').getBoundingClientRect())`));
  await page.eval(`window.first = document.querySelector('[data-name="B"]'); 0`);
  for (let i = 0; i < 20; i++) await page.send("Input.dispatchMouseEvent", { type: "mouseMoved", x: r.x + 20 + 5 * i, y: r.y + 30, button: "none", buttons: 0 });
  await new Promise((done) => setTimeout(done, 200));
  assert.equal(await page.eval(`window.first.isConnected`), false, "the button was drawn again");
  assert.deepEqual(await messages(page), ["ready"]);
});

test("only the group being edited is shown, whole, and its parts can be moved (EDT-3, EDT-4)", { skip }, async () => {
  const page = await pageWith(`hide message box
create stack "Work"
set the rect of stack "Work" to 40,60,440,260
create button "Out"
set the rect of button "Out" to 200,20,300,50
create group "Long"
set the rect of group "Long" to 20,20,150,70
set the lockLoc of group "Long" to true
set the vScrollbar of group "Long" to true
create button "Far" in group "Long"
set the rect of button "Far" to 30,130,110,160
start editing group "Long"
choose pointer tool
put "ready"`);
  await waitForMessage(page, "ready");
  // On the card itself, so nothing cuts it off below the group's rect.
  assert.equal(await page.eval(`document.querySelector('[data-name="Far"]').parentElement.classList.contains("xt-card")`), true);
  assert.equal(await page.eval(`!!document.querySelector('[data-name="Out"]')`), false);
  assert.equal(await page.eval(`document.querySelector(".xt-edit-rect").style.height`), "50px");
  const before = await page.eval(`document.querySelector('[data-name="Far"]').getBoundingClientRect().left`);
  await page.drag('[data-name="Far"]', 40, 0);
  await page.waitFor(`document.querySelector('[data-name="Far"]').getBoundingClientRect().left > ${before} + 20`, { what: "the button moved" });
  const { x, y } = await page.eval(`(() => { const r = document.querySelector('[data-name="Far"]').getBoundingClientRect(); return { x: r.left + 20, y: r.top + 10 }; })()`);
  for (const type of ["mousePressed", "mouseReleased"]) await page.send("Input.dispatchMouseEvent", { type, x, y, button: "right", clickCount: 1 });
  await page.waitFor(`[...document.querySelectorAll(".xt-menu-label")].some((i) => i.textContent === "Stop Editing Group")`, { what: "the menu" });
  await page.click({ selector: ".xt-menu-item", text: "Stop Editing Group" });
  await page.waitFor(`!!document.querySelector('[data-name="Out"]') && !document.querySelector(".xt-edit-rect")`, { what: "the whole card" });
});

test("sound is recorded from Chrome's beeping stand-in for a microphone (REC-6)", { skip }, async () => {
  // A Chrome of its own: in one that had recorded here, a player of a later
  // test never started (2027-01-01), though recording and then playing works
  // in a page, and in a new page of the same Chrome, when tried by itself.
  const own = await Browser.launch({ chrome });
  try {
    const page = await own.open(autorunPage(`set the recordRate to 16
set the recordSampleSize to 16
record sound "Beeps"
put "started:" & the result
put 0 into tLoudest
repeat 15 times
  wait 100 milliseconds
  put max(tLoudest, the recordLoudness) into tLoudest
end repeat
stop recording
put the text of audioClip "Beeps" into tSound
put "heard:" && (tLoudest > 0) && byte 1 to 4 of tSound && (length(tSound) > 30000) && (length(tSound) < 80000)`));
    await waitForMessage(page, "started:");
    await waitForMessage(page, "heard: true RIFF true true");
  } finally {
    await own.close();
  }
});

test("a script pauses at a breakpoint, and the Debugger's buttons carry it on (DBG-16)", { skip }, async () => {
  const page = await pageWith(`
create stack "Work"
set the rect of stack "Work" to 0,60,300,260
create button "Go"
set the rect of button "Go" to 60,20,120,44
-- At the left, where the Script Editor doesn't cover it.
create button "Other"
set the rect of button "Other" to 2,60,34,84
set the script of button "Other" to "on mouseUp; put 99; end mouseUp"
set the script of button "Go" to "on mouseUp" & return & "put 1 into tCount" & return & "breakpoint" & return & "add 1 to tCount" & return & "put tCount" & return & "end mouseUp"
go stack "Work"
`);
  // "Handlers" is also a list of the Script Editor's.
  const palette = `[...document.querySelectorAll(".xt-window")].find((w) => w.querySelector(".xt-title")?.textContent === "Debugger" && w.checkVisibility())`;
  const field = (name) => page.eval(`${palette}?.querySelector('[data-name="${name}"]')?.innerText ?? ""`);
  const shows = (name, text) =>
    page.waitFor(`(${palette}?.querySelector('[data-name="${name}"]')?.innerText ?? "").includes(${JSON.stringify(text)})`, { what: `${text} in ${name}` });
  const gone = () => page.waitFor(`!${palette}`, { what: "the palette to close" });
  await page.click('[data-name="Go"]');
  await shows("Variables", "tCount = 1");
  assert.match(await field("Handlers"), /mouseUp line 3, button "Go"/);
  // The person's stack stands still.
  await page.click('[data-name="Other"]');
  await page.click('[data-name="Step Over"]');
  await shows("Handlers", "line 4");
  await page.click('[data-name="Step Over"]');
  await shows("Variables", "tCount = 2");
  assert.deepEqual(await messages(page), []);
  await page.click('[data-name="Continue"]');
  await waitForMessage(page, "2");
  await gone();
  await page.click('[data-name="Other"]');
  await waitForMessage(page, "99");
  // Stop, and an error while stepping: each ends it, and a click works again.
  await page.click('[data-name="Go"]');
  await shows("Variables", "tCount = 1");
  // DBG-17: a dot beside line 5, by a click, stops there too.
  await page.click('[data-name="Breakpoints"] [data-line="5"]');
  await page.waitFor(`document.querySelector('[data-name="Breakpoints"]').innerText.includes("●")`, { what: "the dot" });
  // A line typed above moves the dot, and the field keeps its undo.
  const script = `document.querySelector('[data-name="Script"]')`;
  await page.click('[data-name="Script"]');
  const before = await page.eval(`(() => { const f = ${script}; f.setSelectionRange(0, 0); window.kept = f; return f.value; })()`);
  await page.press("-- a\n");
  await page.waitFor(`document.querySelector('[data-name="Breakpoints"] [data-line="6"]').innerText.includes("●")`, { what: "the dot a line lower" });
  assert.ok(await page.eval(`${script} === window.kept`), "the field was not drawn again");
  for (let i = 0; i < 8 && (await page.eval(`${script}.value`)) !== before; i++) await page.eval(`document.execCommand("undo")`);
  assert.equal(await page.eval(`${script}.value`), before);
  await page.waitFor(`document.querySelector('[data-name="Breakpoints"] [data-line="5"]').innerText.includes("●")`, { what: "the dot back" });
  await page.click('[data-name="Continue"]');
  await shows("Handlers", "line 5");
  if (process.env.SHOT) writeFileSync(process.env.SHOT, Buffer.from((await page.send("Page.captureScreenshot")).data, "base64"));
  await page.click('[data-name="Stop"]');
  await gone();
  assert.deepEqual(await messages(page), ["2", "99"]);
});

test("Command-period stops a script that never waits (INT-2)", { skip }, async () => {
  const page = await pageWith(`create button "Go"
set the rect of button "Go" to 20,20,120,48
set the script of button "Go" to "on mouseUp; global n; repeat forever; add 1 to n; end repeat; put 99; end mouseUp"
create button "Tell"
set the rect of button "Tell" to 20,60,120,88
set the script of button "Tell" to "on mouseUp; global n; put (n > 0); end mouseUp"`);
  await page.click('[data-name="Go"]');
  await new Promise((r) => setTimeout(r, 300));
  const mac = await page.eval(`/Mac/.test(navigator.platform)`);
  for (const type of ["keyDown", "keyUp"]) {
    await page.send("Input.dispatchKeyEvent", { type, key: ".", code: "Period", windowsVirtualKeyCode: 190, modifiers: mac ? 4 : 2 });
  }
  await page.click('[data-name="Tell"]');
  await waitForMessage(page, "true");
  assert.ok(!(await messages(page)).includes("99"));
});

test("a button reverts its own stack to the saved one (RVT-1)", { skip }, async () => {
  const page = await pageWith(`set the name of this stack to "Work"
create button "Back"
set the rect of button "Back" to 20,20,140,48
set the script of button "Back" to "on mouseUp; revert; put 7 & the uMark of this stack; end mouseUp"
save this stack as "work.xtstack.html"
set the uMark of this stack to "changed"
create button "Extra"
set the rect of button "Extra" to 20,60,140,88
hide message box`);
  await page.waitFor(`document.querySelector('[data-name="Extra"]')`, { what: "the change" });
  await page.click('[data-name="Back"]');
  await waitForMessage(page, "7");
  await page.waitFor(`!document.querySelector('[data-name="Extra"]') && document.querySelectorAll('[data-name="Back"]').length === 1`, { what: "the saved stack, in one window" });
});

test("clicking a card button runs its mouseUp handler", { skip }, async () => {
  const page = await pageWith(`
create button "Go"
set the rect of button "Go" to "20,20,140,48"
set the script of button "Go" to "on mouseUp; put clicked; end mouseUp"
`);
  await page.click(".xt-button");
  await waitForMessage(page, "clicked");
});

test("a menu's marks are drawn, not shown as text", { skip }, async () => {
  // MNU-36: MetaCard's Window and Text menus: `!r` a diamond, `!u` none,
  // marks before a submenu item's tabs, a separator in a submenu, `\\(` and
  // `//` plain characters, `&` hidden, `/X` a shortcut.
  const page = await pageWith(`
create button "Win"
set the style of button "Win" to "menu"
set the menuMode of button "Win" to "pulldown"
set the rect of button "Win" to "20,20,140,44"
set the text of button "Win" to "!rMessage Box" & return & "!uTools" & return & "-" & return & "\\(Default)" & return & "A//B" & return & "&Open/O" & return & "Font" & return & "!u" & tab & "none"
`);
  await page.click('[data-name="Win"]');
  await page.waitFor(`!!document.querySelector(".xt-menu")`, { what: "the menu" });
  const rows = await page.eval(`[...document.querySelector(".xt-menu").children].map((e) => e.classList.contains("xt-menu-separator") ? "-" : [...e.children].map((c) => c.textContent).join("|"))`);
  const mac = await page.eval(`/Mac/.test(navigator.platform)`);
  assert.deepEqual(rows, ["\u25C6|Message Box|", "|Tools|", "-", "|(Default)|", "|A/B|", `|Open|${mac ? "\u2318O" : "Ctrl+O"}`, "|Font|\u25B8"]);
  assert.equal(await page.eval(`document.querySelector(".xt-menu-item").getAttribute("role")`), "menuitemradio");
});

test("clicking an image or a graphic runs its mouse handlers", { skip }, async () => {
  // Images and graphics get the same mouse messages as buttons, as in
  // OpenXTalk.
  const page = await pageWith(`
create image "Pic"
set the rect of image "Pic" to "20,20,120,100"
set the script of image "Pic" to "on mouseDown; put down; end mouseDown" & return & "on mouseUp; put up; end mouseUp"
create graphic "Box"
set the style of graphic "Box" to "rectangle"
set the filled of graphic "Box" to true
set the rect of graphic "Box" to "150,20,250,100"
set the script of graphic "Box" to "on mouseUp; put shape; end mouseUp"
`);
  await page.click(".xt-image");
  await waitForMessage(page, "down");
  await waitForMessage(page, "up");
  await page.click(".xt-graphic");
  await waitForMessage(page, "shape");
});

test("typing into a field reaches the engine", { skip }, async () => {
  const page = await pageWith(`
create field "Notes"
set the rect of field "Notes" to "20,20,220,80"
create button "Read"
set the rect of button "Read" to "20,100,140,128"
set the script of button "Read" to "on mouseUp; put field 1; end mouseUp"
`);
  await page.click(".xt-field");
  await page.type("typed in Chrome");
  await page.click(".xt-button");
  await waitForMessage(page, "typed in Chrome");
});

test("a styled field is drawn styled, and typing keeps its styles", { skip }, async () => {
  // STY-8.
  const page = await pageWith(`
create field "Notes"
set the rect of field "Notes" to "20,20,260,80"
set the htmlText of field "Notes" to "<p>a <b>bold</b> word</p>"
create button "Read"
set the rect of button "Read" to "20,100,140,128"
set the script of button "Read" to "on mouseUp; put the htmlText of field 1; end mouseUp"
select after char 6 of field "Notes"
`);
  assert.equal(await page.eval(`document.querySelector(".xt-field b, .xt-field span[style*=bold]")?.textContent`), "bold");
  await page.type("er");
  await page.click(".xt-button");
  await waitForMessage(page, "<p>a <b>bolder</b> word</p>");
});

test("lists show their markers, which are no part of the text", async () => {
  // PAR-9: each level is 24 pixels in, or the line's listIndent; typing
  // Return in a list makes the next item.
  const page = await pageWith(`
create field "Notes"
set the rect of field "Notes" to "20,20,260,220"
put "one" & return & "two" & return & "three" & return & "end" into field "Notes"
set the listStyle of line 1 to 3 of field "Notes" to "decimal"
set the listDepth of line 2 of field "Notes" to 2
set the listIndent of line 3 of field "Notes" to 40
select after line 3 of field "Notes"
`);
  const lines = () =>
    page.eval(`JSON.stringify([...document.querySelectorAll('[data-name="Notes"] .xt-line')].map((b) => {
      const text = b.querySelector("span")?.firstChild;
      const r = document.createRange();
      if (text) { r.setStart(text, 0); r.setEnd(text, 1); }
      return [getComputedStyle(b, "::before").content, Math.round(r.getBoundingClientRect().left)];
    }))`).then(JSON.parse);
  const at = await lines();
  assert.deepEqual(at.map(([mark]) => mark), ['"1."', '"1."', '"2."', "none"]);
  const left = at[3][1];
  assert.deepEqual(at.map(([, x]) => x - left), [24, 48, 40, 0]);
  const text = `document.querySelector('[data-name="Notes"]').value`;
  assert.equal(await page.eval(text), "one\ntwo\nthree\nend");
  await page.eval(`(() => { const f = document.querySelector('[data-name="Notes"]'); f.focus(); f.setSelectionRange(13, 13); })()`);
  await page.key("Enter");
  await page.waitFor(`document.querySelectorAll('[data-name="Notes"] .xt-line').length === 5`, { what: "a new item" });
  assert.equal((await lines())[3][0], '"3."');
});

test("lines are drawn with their own borders, colors, and alignment", { skip }, async () => {
  // PAR-12: the color and border leave out the space above and below.
  const page = await pageWith(`
create field "Notes"
set the rect of field "Notes" to "20,20,260,220"
put "one" & return & "two" & return & "three" & return & "four" into field "Notes"
set the backgroundColor of line 1 to 2 of field "Notes" to "yellow"
set the spaceBelow of line 1 of field "Notes" to 10
set the spaceAbove of line 2 of field "Notes" to 6
set the leftIndent of line 2 of field "Notes" to 20
set the borderWidth of line 2 of field "Notes" to 3
set the padding of line 2 of field "Notes" to 5
set the hidden of line 3 of field "Notes" to true
set the textAlign of line 4 of field "Notes" to "right"
`);
  const boxes = await page
    .eval(`JSON.stringify([...document.querySelectorAll('[data-name="Notes"] .xt-line')].map((b) => {
      const box = b.getBoundingClientRect();
      const r = document.createRange();
      r.setStart(b.querySelector("span").firstChild, 0);
      r.setEnd(b.querySelector("span").firstChild, 3);
      const text = r.getBoundingClientRect();
      return { left: box.left, right: box.right, top: box.top, bottom: box.bottom, height: box.height, textLeft: text.left, textRight: text.right };
    }))`)
    .then(JSON.parse);
  const [one, two, three, four] = boxes;
  const near = (a, b, what) => assert.ok(Math.abs(a - b) < 1, `${what}: ${a}, not ${b}`);
  near(two.top - one.bottom, 16, "the space between the colors");
  near(two.left - one.left, 20, "the border's place");
  near(two.textLeft - two.left, 8, "the text inside border and padding");
  near(two.height - one.height, 16, "the taller line");
  assert.equal(three.height, 0);
  near(four.top, two.bottom, "the line after a hidden one");
  assert.ok(four.right - four.textRight < 25 && four.textLeft - four.left > 100, "right aligned");
  assert.equal(await page.eval(`document.querySelector('[data-name="Notes"]').value`), "one\ntwo\nthree\nfour");
});

test("lines are drawn with their indents and space, and typing moves them along", { skip }, async () => {
  // PAR-3, PAR-5.
  const page = await pageWith(`
create field "Notes"
set the rect of field "Notes" to "20,20,260,220"
put "one" & return & "two" & return & "three" into field "Notes"
set the firstIndent of field "Notes" to 7
set the leftIndent of line 2 of field "Notes" to 20
set the firstIndent of line 2 of field "Notes" to 5
set the spaceBelow of line 2 of field "Notes" to 10
set the spaceAbove of line 3 of field "Notes" to 6
create button "Read"
set the rect of button "Read" to "280,20,360,48"
set the script of button "Read" to "on mouseUp; put the htmlText of field 1; end mouseUp"
select before line 3 of field "Notes"
`);
  // Where each line's first character is, from the first line's.
  const places = `(() => {
    const at = [...document.querySelectorAll('[data-name="Notes"] .xt-line')].map((b) => {
      const r = document.createRange();
      r.setStart(b.querySelector("span").firstChild, 0);
      r.setEnd(b.querySelector("span").firstChild, 1);
      return r.getBoundingClientRect();
    });
    return JSON.stringify(at.map((r) => [Math.round(r.left - at[0].left), Math.round(r.top - at[0].top)]));
  })()`;
  const [, two, three] = JSON.parse(await page.eval(places));
  assert.deepEqual([two[0], three[0]], [18, 0]);
  // The space between lines adds up: 10 below and 6 above.
  assert.equal(three[1] - two[1], two[1] + 16);
  // A Return splits line 2, and both halves keep its settings; Backspace at
  // the start of a line joins it to the one before.
  const second = (text) => `<p firstindent="5" leftindent="20" spacebelow="10">${text}</p>`;
  const read = async (html) => {
    await page.click('[data-name="Read"]');
    await waitForMessage(page, html);
  };
  const caret = (n) =>
    page.eval(`(() => { const f = document.querySelector('[data-name="Notes"]'); f.focus(); f.setSelectionRange(${n}, ${n}); return f.selectionStart; })()`);
  // Backspace as a person's key press, which Chrome edits with.
  const backspace = async () => {
    for (const type of ["keyDown", "keyUp"]) {
      await page.send("Input.dispatchKeyEvent", { type, key: "Backspace", code: "Backspace", windowsVirtualKeyCode: 8 });
    }
  };
  assert.equal(await caret(5), 5);
  await page.key("Enter");
  await page.waitFor(`document.querySelectorAll('[data-name="Notes"] .xt-line').length === 4`, { what: "a block for each half" });
  await read(`<p>one</p>\n${second("t")}\n${second("wo")}\n<p spaceabove="6">three</p>`);
  assert.equal(await caret(6), 6);
  await backspace();
  await read(`<p>one</p>\n${second("two")}\n<p spaceabove="6">three</p>`);
  assert.equal(await caret(4), 4);
  await backspace();
  await page.waitFor(`document.querySelectorAll('[data-name="Notes"] .xt-line').length === 2`, { what: "the joined line's block" });
  // The caret stays where the lines met, for each key.
  await page.press("!?");
  await read(`<p>one!?two</p>\n<p spaceabove="6">three</p>`);
});

test("clicking link text in a locked field sends linkClicked", { skip }, async () => {
  const page = await pageWith(`
create field "Help"
set the rect of field "Help" to "20,20,260,80"
put "see the docs" into field "Help"
set the linkText of word 3 of field "Help" to "docs.html"
set the lockText of field "Help" to true
set the script of field "Help" to "on linkClicked pLink; put clicked && pLink; end linkClicked"
`);
  await page.click({ selector: ".xt-field [data-link]", text: "docs" });
  await waitForMessage(page, "clicked docs.html");
});

test("the fontNames has the fonts found here, and the selection takes a size", { skip }, async () => {
  // FNT-1, STY-9.
  const page = await pageWith(`
create field "F"
set the rect of field "F" to "20,20,260,80"
put "one two" into field "F"
select word 2 of field "F"
set the textFont of the selection to "monospace"
set the textSize of the selection to 33
put "fonts" && (the number of lines of the fontNames > 3)
`);
  await waitForMessage(page, "fonts true");
  const look = JSON.parse(await page.eval(`(() => {
    const c = getComputedStyle([...document.querySelectorAll(".xt-field span")].find((s) => s.textContent === "two"));
    return JSON.stringify([c.fontSize, c.fontFamily]);
  })()`));
  assert.equal(look[0], "33px");
  assert.match(look[1], /, monospace$/);
});

test("a stack saved in OpenXTalk's format downloads whole, and Save As offers it (STA-28, STA-29)", { skip }, async () => {
  const page = await pageWith(`
create stack "Dl"
set the defaultStack to "Dl"
create button "Go"
set the label of button "Go" to "Grün"
save stack "Dl" as "dl.oxtstack"
put "saved:" & the result
put the number of bytes in url "binfile:dl.oxtstack"
`);
  const puts = await messages(page);
  assert.equal(puts.at(-2), "saved:", JSON.stringify([puts, await consoleLines(page)]));
  const saved = Number(puts.at(-1));
  // Catch the download the page offers instead of letting it happen.
  const offered = async (call) =>
    JSON.parse(
      await page.eval(`(async () => {
        let got = null;
        const click = HTMLAnchorElement.prototype.click;
        HTMLAnchorElement.prototype.click = function () { got = { href: this.href, name: this.download }; };
        const answer = ${call};
        HTMLAnchorElement.prototype.click = click;
        const blob = got && (await (await fetch(got.href)).blob());
        const bytes = blob ? [...new Uint8Array(await blob.arrayBuffer())] : [];
        return JSON.stringify({ answer, name: got?.name, type: blob?.type, head: String.fromCharCode(...bytes.slice(0, 4)), length: bytes.length, high: bytes.filter((b) => b > 127).length });
      })()`),
    );
  const got = await offered(`xtDownloadStack("dl.oxtstack", false)`);
  assert.equal(got.answer, "");
  assert.equal(got.name, "dl.oxtstack");
  assert.equal(got.type, "application/octet-stream");
  assert.equal(got.head, "REVO");
  // Every byte as saved: read as text, each byte above 127 would come
  // out as a three-byte replacement character, and the file longer.
  assert.ok(saved > 0 && got.high > 0, "a binary file");
  assert.equal(got.length, saved);
  // STA-29: Save As's own step offers the same file on a web page.
  const again = await offered(`xtOfferSavedStack("dl.oxtstack")`);
  assert.equal(again.name, "dl.oxtstack");
  assert.equal(again.length, got.length);
});

test("a stack's text sizes follow the page's text scale, 1 without text zoom (FNT-6)", { skip }, async () => {
  const page = await pageWith(`
create field "F"
set the rect of field "F" to "20,20,260,80"
set the textSize of field "F" to 20
put "scaled" into field "F"
put "ready"
`);
  await waitForMessage(page, "ready");
  const size = () => page.eval(`getComputedStyle(document.querySelector('[data-name="F"]')).fontSize`);
  // Chrome zooms text only never, so the page finds nothing to undo.
  assert.equal(await page.eval(`document.documentElement.style.getPropertyValue("--xt-text-scale")`), "1");
  assert.equal(await size(), "20px");
  // As the page sets it under a text zoom of 2: half of each size.
  await page.eval(`document.documentElement.style.setProperty("--xt-text-scale", "0.5")`);
  assert.equal(await size(), "10px");
  assert.equal(await page.eval(`getComputedStyle(document.querySelector(".xt-title")).fontSize`), "6.5px");
  await page.eval(`document.documentElement.style.setProperty("--xt-text-scale", "1")`);
});

test("a button and a field are drawn in the text font and size of their stack", { skip }, async () => {
  // EFF-7: they start with none of their own, so they take the stack's;
  // a button that sets its own keeps it; one in a plain stack is 12.
  const page = await pageWith(`
set the textFont of this stack to "monospace"
set the textSize of this stack to 18
create button "B"
set the rect of button "B" to "20,20,160,50"
create field "F"
set the rect of field "F" to "20,60,260,100"
create button "Own"
set the rect of button "Own" to "20,110,160,140"
set the textSize of button "Own" to 12
put "sized" && the effective textSize of button "B"
`);
  await waitForMessage(page, "sized 18");
  const look = JSON.parse(await page.eval(`(() => {
    const of = (name) => document.querySelector('.xt-part[data-name="' + name + '"]');
    const b = getComputedStyle(of("B")), own = getComputedStyle(of("Own"));
    return JSON.stringify([b.fontSize, b.fontFamily, own.fontSize]);
  })()`));
  assert.equal(look[0], "18px");
  assert.match(look[1], /monospace/);
  assert.equal(look[2], "12px");
});

test("the defaultMenubar is drawn along the top of the screen, outside every window", { skip }, async () => {
  // MNU-16
  const page = await pageWith(`
create group "Menus"
create button "Things" in group "Menus"
set the style of button "Things" to "menu"
set the text of button "Things" to "One" & return & "Two"
set the script of group "Menus" to "on menuPick p; put picked && p; end menuPick"
set the visible of group "Menus" to false
set the defaultMenubar to the long id of group "Menus"
put ready
`);
  await waitForMessage(page, "ready");
  await page.click({ selector: "#menubar .xt-menubar-item", text: "Things" });
  await page.click({ selector: ".xt-menu-item", text: "Two" });
  await waitForMessage(page, "picked Two");
  // In the Screen section, right above the screen where windows are drawn.
  assert.equal(
    await page.eval(`(() => {
      const bar = document.querySelector("#menubar");
      const screen = document.querySelector("#screen-view").getBoundingClientRect();
      return Boolean(bar.closest(".card-section")) && Math.round(bar.getBoundingClientRect().bottom) === Math.round(screen.top);
    })()`),
    true,
  );
});

test("a graphic's points have handles that drag them", { skip }, async () => {
  // EDM-12: in Browse, whatever the tool; undo takes it back.
  const page = await pageWith(`
create graphic "P"
set the style of graphic "P" to "polygon"
set the points of graphic "P" to "20,20" & return & "100,20" & return & "60,90"
set the editMode of graphic "P" to "polygon"
create button "Show"
set the rect of button "Show" to "200,20,300,50"
set the script of button "Show" to "on mouseUp; put the points of graphic 1 into t; replace return with space in t; put t; end mouseUp"
put ready
`);
  await waitForMessage(page, "ready");
  await page.waitFor(`document.querySelectorAll(".xt-point").length === 3`, { what: "three handles" });
  await page.drag('.xt-point[data-index="3"]', 20, 10);
  await page.click({ selector: ".xt-button", text: "Show" });
  await waitForMessage(page, "20,20 100,20 80,100");
});

test("a path's control point has a handle and a handlebar, and drags", { skip }, async () => {
  // GRC-6: the curve follows; on release the path is set.
  const page = await pageWith(`
create graphic "Wave"
set the svgPath of graphic "Wave" to "M0 0 C0 40 100 40 100 0"
set the rect of graphic "Wave" to "20,20,122,52"
set the editMode of graphic "Wave" to "polygon"
create button "Show"
set the rect of button "Show" to "200,100,300,130"
set the script of button "Show" to "on mouseUp; put the svgPath of graphic 1; end mouseUp"
put ready
`);
  await waitForMessage(page, "ready");
  await page.waitFor(
    `document.querySelectorAll(".xt-point").length === 4 && document.querySelectorAll(".xt-control-point").length === 2 && document.querySelectorAll(".xt-handlebars line").length === 2`,
    { what: "two points, two control points, two handlebars" },
  );
  await page.drag('.xt-point[data-index="2"]', 0, 10);
  await page.click({ selector: ".xt-button", text: "Show" });
  await waitForMessage(page, "M0 0 C0 50 100 40 100 0");
});

test("Option-double-clicking a point curves it, and a line gets a point", { skip }, async () => {
  // GRC-11, GRC-12: the points stay until a point is curved.
  const page = await pageWith(`
create graphic "P"
set the style of graphic "P" to "line"
set the points of graphic "P" to "20,20" & return & "100,20" & return & "180,20"
set the editMode of graphic "P" to "polygon"
create button "Show"
set the rect of button "Show" to "200,100,300,130"
set the script of button "Show" to "on mouseUp; put the points of graphic 1 into t; replace return with space in t; put t && (the svgPath of graphic 1 contains numToChar(67)); end mouseUp"
put ready
`);
  await waitForMessage(page, "ready");
  await page.waitFor(`document.querySelectorAll(".xt-point").length === 3`, { what: "three handles" });
  // The button works before anything is done.
  await page.click({ selector: ".xt-button", text: "Show" });
  await waitForMessage(page, "20,20 100,20 180,20 false");
  // Option-double-click on the line at 60,20 on the card.
  const at = await page.waitFor(
    `(() => { const r = document.querySelector(".xt-top .xt-card")?.getBoundingClientRect();
      return r ? { x: r.left + 60, y: r.top + 21 } : null; })()`,
    { what: "the card" },
  );
  // With Option held near the line, the cursor says a point will be
  // added; over a point, that it will be switched (GRC-14).
  await page.send("Input.dispatchKeyEvent", { type: "rawKeyDown", key: "Alt", code: "AltLeft", modifiers: 1 });
  await page.send("Input.dispatchMouseEvent", { type: "mouseMoved", x: at.x, y: at.y, modifiers: 1 });
  await page.waitFor(
    `document.documentElement.classList.contains("xt-option") && !!document.querySelector(".xt-card.xt-add-point")`,
    { what: "the add-point cursor" },
  );
  assert.match(await page.eval(`getComputedStyle(document.querySelector('.xt-point[data-index="2"]')).cursor`), /url\(/);
  await page.send("Input.dispatchMouseEvent", { type: "mouseMoved", x: at.x, y: at.y + 30, modifiers: 1 });
  await page.waitFor(`!document.querySelector(".xt-card.xt-add-point")`, { what: "no add-point cursor away from the line" });
  await page.send("Input.dispatchMouseEvent", { type: "mouseMoved", x: at.x, y: at.y, modifiers: 1 });
  // Every press, release, and click the page gets, for a failure to show
  // where a lost click went (the known issue).
  await page.eval(`window.xtEvents = []; for (const type of ["pointerdown", "pointerup", "click", "dblclick"])
    addEventListener(type, (e) => xtEvents.push(type + " " + (e.target.className?.baseVal ?? e.target.className ?? e.target.nodeName) + (e.altKey ? " alt" : "") + " " + e.detail), { capture: true });`);
  const events = async () => page.eval(`JSON.stringify(window.xtEvents)`);
  for (const clickCount of [1, 2]) {
    await page.send("Input.dispatchMouseEvent", { type: "mouseMoved", x: at.x, y: at.y, modifiers: 1 });
    await page.mouse("mousePressed", at.x, at.y, { clickCount, modifiers: 1 });
    await page.mouse("mouseReleased", at.x, at.y, { clickCount, modifiers: 1 });
  }
  await page.send("Input.dispatchKeyEvent", { type: "keyUp", key: "Alt", code: "AltLeft" });
  // The new handle is the second, on the line near 60,20 of the card. (A
  // click right after an Option-double-click is sometimes lost: a known
  // issue, docs/design/graphic-paths.md, so the handles are read here.)
  await page.waitFor(
    `(() => { const card = document.querySelector(".xt-top .xt-card")?.getBoundingClientRect();
      const h = document.querySelector('.xt-point[data-index="2"]')?.getBoundingClientRect();
      if (!card || !h || document.querySelectorAll(".xt-point").length !== 4) return false;
      const x = h.left + h.width / 2 - card.left, y = h.top + h.height / 2 - card.top;
      return Math.abs(x - 60) <= 2 && Math.abs(y - 20) <= 1; })()`,
    { what: "a fourth handle on the line near 60,20" },
  );
  // A plain double-click on the third point changes nothing; with Option
  // held, it curves (GRC-11).
  await page.click('.xt-point[data-index="3"]');
  await page.click('.xt-point[data-index="3"]', { clickCount: 2 });
  await new Promise((done) => setTimeout(done, 300));
  assert.equal(await page.eval(`document.querySelectorAll(".xt-control-point, .xt-point-selected").length`), 0);
  await page.click('.xt-point[data-index="3"]', { modifiers: 1 });
  await page.click('.xt-point[data-index="3"]', { clickCount: 2, modifiers: 1 });
  await page
    // The segments on both sides are curves now, each with two control
    // points.
    .waitFor(`document.querySelectorAll(".xt-control-point").length === 4`, { what: "the curves' four control points" })
    .catch(async (err) => {
      throw new Error(`${err.message}; events: ${await events()}`);
    });
  // The point is selected; a third click deselects it (GRC-13).
  await page.waitFor(`document.querySelectorAll(".xt-point-selected").length === 1`, { what: "the selected point" });
  await page.click(".xt-point-selected");
  await page.waitFor(`document.querySelectorAll(".xt-point-selected").length === 0`, { what: "no selected point" });
});

test("a graphic's SVG path is drawn stretched into its rect", { skip }, async () => {
  // GRC-3, GRC-5.
  const page = await pageWith(`
create graphic "Wave"
set the rect of graphic "Wave" to "20,20,220,70"
set the SVGPath of graphic "Wave" to "M0 0 C0 40 100 40 100 0"
put ready
`);
  await waitForMessage(page, "ready");
  await page.waitFor(
    `(() => { const s = document.querySelector(".xt-shape[viewBox]"); return s && s.getAttribute("viewBox") === "0 0 100 30" && s.getAttribute("width") === "198" && s.querySelector("path").getAttribute("d") === "M0 0 C0 40 100 40 100 0"; })()`,
    { what: "the path, in a viewBox of its own box" },
  );
});

test("an svgIcon is drawn filled with its foreColor, keeping its shape", { skip }, async () => {
  // WID-1, GRC-8.
  const page = await pageWith(`
create svgIcon "Play"
set the rect of widget "Play" to "20,20,120,60"
set the foreColor of widget "Play" to "red"
set the iconPath of widget "Play" to "M0 0 L10 5 L0 10 Z"
set the angle of widget "Play" to 90
set the flipped of widget "Play" to true
put ready
`);
  await waitForMessage(page, "ready");
  await page.waitFor(
    `(() => { const s = document.querySelector(".xt-shape[viewBox]"); const p = s && s.querySelector("path"); return p && s.getAttribute("preserveAspectRatio") === "xMidYMid meet" && p.getAttribute("stroke") === "none" && /red|255, 0, 0|#ff0000/i.test(p.getAttribute("fill")) && p.getAttribute("transform") === "rotate(90) scale(1,-1)"; })()`,
    { what: "the icon, filled red, keeping its shape, flipped and turned" },
  );
});

test("part of an oval is drawn as an arc", { skip }, async () => {
  // GRC-10.
  const page = await pageWith(`
create graphic "Quarter"
set the style of graphic "Quarter" to "oval"
set the rect of graphic "Quarter" to "20,20,120,120"
set the arcAngle of graphic "Quarter" to 90
put ready
`);
  await waitForMessage(page, "ready");
  await page.waitFor(
    `document.querySelector(".xt-shape path")?.getAttribute("d") === "M99.5,50A49.5,49.5 0 0 0 50,0.5"`,
    { what: "a quarter arc from 3 o'clock up to 12" },
  );
});

test("a menubar menu opens and its item sends menuPick", { skip }, async () => {
  const page = await pageWith(`
create menu "Fun"
put "Hello,Bye" into menu "Fun"
set the script of button "Fun" of group "Menubar" to "on menuPick p; put picked && p; end menuPick"
`);
  await page.click({ selector: ".xt-menubar-item", text: "Fun" });
  await page.click({ selector: ".xt-menu-item", text: "Bye" });
  await waitForMessage(page, "picked Bye");
  // The menu closes after a choice.
  await page.waitFor(`!document.querySelector(".xt-menu")`, { what: "the menu to close" });
});

test("an option menu shows the item chosen", { skip }, async () => {
  const page = await pageWith(`
create button "Size"
set the style of button "Size" to "menu"
set the menuMode of button "Size" to "option"
set the text of button "Size" to "Small" & return & "Large"
set the rect of button "Size" to "20,20,140,44"
`);
  await page.click(".xt-button");
  await page.click({ selector: ".xt-menu-item", text: "Large" });
  await page.waitFor(`document.querySelector(".xt-button").textContent.startsWith("Large")`, { what: "the label Large" });
});

test("a cascade menu opens to its right, and a popup where it was clicked", { skip }, async () => {
  // MNU-15.
  const page = await pageWith(`
create button "More"
set the style of button "More" to "menu"
set the menuMode of button "More" to "cascade"
set the text of button "More" to "One" & return & "Two"
set the rect of button "More" to "20,20,140,44"
create button "Pop"
set the style of button "Pop" to "menu"
set the menuMode of button "Pop" to "popup"
set the text of button "Pop" to "Three"
set the rect of button "Pop" to "20,80,220,140"
`);
  const box = (sel) => page.eval(`JSON.stringify(document.querySelector(${JSON.stringify(sel)}).getBoundingClientRect())`).then(JSON.parse);
  await page.click('.xt-button[data-name="More"]');
  await page.waitFor(`document.querySelector(".xt-menu")`, { what: "the cascade menu" });
  const [button, menu] = [await box('.xt-button[data-name="More"]'), await box(".xt-menu")];
  assert.ok(menu.left >= button.right - 3, `menu at ${menu.left}, button ends at ${button.right}`);
  assert.ok(Math.abs(menu.top - button.top) < 8);
  assert.match(await page.eval(`document.querySelector('.xt-button[data-name="More"]').textContent`), /\u25b8$/);
  await page.key("Escape");
  await page.waitFor(`!document.querySelector(".xt-menu")`, { what: "the menu to close" });
  // A popup opens at the click: the middle of the button here.
  await page.click('.xt-button[data-name="Pop"]');
  await page.waitFor(`document.querySelector(".xt-menu")`, { what: "the popup menu" });
  const [pop, list] = [await box('.xt-button[data-name="Pop"]'), await box(".xt-menu")];
  assert.ok(Math.abs(list.left - (pop.left + pop.width / 2)) < 3, `${list.left} vs ${pop.left + pop.width / 2}`);
  assert.ok(Math.abs(list.top - (pop.top + pop.height / 2)) < 3);
});

test("submenus open beside their items, and a choice gives its path", { skip }, async () => {
  const page = await pageWith(`create button "B"
set the style of button "B" to "menu"
set the menuMode of button "B" to "option"
set the text of button "B" to "One" & return & "More" & return & tab & "Two" & return & tab & "Deep" & return & tab & tab & "Three"
set the script of button "B" to "on menuPick w; put w; end menuPick"
set the rect of button "B" to "20,20,140,44"`);
  await page.click('[data-name="B"]');
  const menus = `document.querySelectorAll(".xt-menu").length`;
  for (const [item, open] of [["More", 2], ["Deep", 3]]) {
    const at = JSON.parse(await page.eval(`JSON.stringify((({ left, top, width, height }) => [left + width / 2, top + height / 2])([...document.querySelectorAll(".xt-menu-item")].find((i) => i.textContent.includes("${item}")).getBoundingClientRect()))`));
    await page.send("Input.dispatchMouseEvent", { type: "mouseMoved", x: at[0], y: at[1] });
    await page.waitFor(`${menus} === ${open}`, { what: `${item}'s submenu` });
  }
  await page.click({ selector: ".xt-menu-item", text: "Three" });
  await waitForMessage(page, "More|Deep|Three");
  assert.equal(await page.eval(menus), 0);
});

test("mouse messages carry the button, and mouseRelease, mouseMove, and mouseWithin are sent", { skip }, async () => {
  // EVT-16 to EVT-18.
  const page = await pageWith(`global gLog
create button "B"
set the rect of button "B" to "20,20,140,60"
set the script of button "B" to "global gLog" & return & "on mouseDown n; put d & n & space after gLog; end mouseDown" & return & "on mouseUp n; put u & n & space after gLog; end mouseUp" & return & "on mouseRelease n; put r & n & space after gLog; end mouseRelease" & return & "on mouseDoubleDown n; put dd & n & space after gLog; end mouseDoubleDown"
create button "M"
set the rect of button "M" to "20,80,140,120"
set the script of button "M" to "on mouseMove x, y; set the label of me to x & comma & y; end mouseMove"
create button "W"
set the rect of button "W" to "20,140,140,180"
set the script of button "W" to "local n" & return & "on mouseWithin; add 1 to n; set the label of me to within && n; end mouseWithin"
create button "Log"
set the rect of button "Log" to "20,200,300,230"
set the script of button "Log" to "global gLog" & return & "on mouseUp; set the label of me to gLog; put empty into gLog; end mouseUp"
hide message box`);
  const at = async (name) => JSON.parse(await page.eval(`JSON.stringify((({ left, top }) => [left, top])(document.querySelector('[data-name="${name}"]').getBoundingClientRect()))`));
  const mouse = (type, [x, y], button = "none", buttons = 0) => page.send("Input.dispatchMouseEvent", { type, x, y, button, buttons, clickCount: button === "none" ? 0 : 1 });
  const [bx, by] = await at("B");
  const on = [bx + 30, by + 15];
  const off = [bx + 200, by + 15];
  const logged = async (text) => {
    await page.click('[data-name="Log"]');
    await page.waitFor(`document.querySelector('[data-name="Log"]').textContent.trim() === ${JSON.stringify(text)}`, { what: text });
  };
  for (const [button, bit] of [["right", 2], ["middle", 4], ["left", 1]]) {
    await mouse("mousePressed", on, button, bit);
    await mouse("mouseReleased", on, button);
  }
  await logged("d3 u3 d2 u2 d1 u1");
  // Let go elsewhere; a press of another button isn't a double-click.
  await mouse("mousePressed", on, "right", 2);
  await mouse("mouseMoved", off, "right", 2);
  await mouse("mouseReleased", off, "right");
  await mouse("mousePressed", on, "left", 1);
  await mouse("mouseMoved", off, "left", 1);
  await mouse("mouseReleased", off, "left");
  await logged("d3 r3 d1 r1");
  // mouseMove has the pointer's place on the card, over the part, and goes
  // on to the part pressed when the pointer leaves it.
  const [mx, my] = await at("M");
  const label = (name) => `document.querySelector('[data-name="${name}"]').textContent.trim()`;
  await mouse("mouseMoved", [mx + 10, my + 10]);
  await page.waitFor(`${label("M")} === "30,90"`, { what: "mouseMove" });
  await mouse("mousePressed", [mx + 10, my + 10], "left", 1);
  await mouse("mouseMoved", [mx + 200, my + 5], "left", 1);
  await page.waitFor(`${label("M")} === "220,85"`, { what: "mouseMove outside it" });
  await mouse("mouseReleased", [mx + 200, my + 5], "left");
  // mouseWithin goes on with the pointer still, and ends as it leaves.
  const [wx, wy] = await at("W");
  await mouse("mouseMoved", [wx + 10, wy + 10]);
  await page.waitFor(`Number(${label("W")}.split(" ")[1]) >= 3`, { what: "mouseWithin" });
  await mouse("mouseMoved", [wx + 250, wy + 10]);
  await new Promise((r) => setTimeout(r, 300));
  const then = await page.eval(label("W"));
  await new Promise((r) => setTimeout(r, 400));
  assert.equal(await page.eval(label("W")), then);
});

test("a right click can open a menu from a script", { skip }, async () => {
  // EVT-16, MNU-30: OpenXTalk's way to a context menu.
  const page = await pageWith(`create button "Menu"
set the style of button "Menu" to "menu"
set the text of button "Menu" to "One" & return & "Two"
set the visible of button "Menu" to false
set the script of button "Menu" to "on menuPick w; set the label of button Target to w; end menuPick"
create button "Target"
set the rect of button "Target" to "20,20,140,60"
set the script of button "Target" to "on mouseDown n; if n is 3 then popup button Menu; end mouseDown" & return & "on mouseUp n; set the label of me to wrong; end mouseUp"`);
  const [x, y] = JSON.parse(await page.eval(`JSON.stringify((({ left, top }) => [left + 9, top + 9])(document.querySelector('[data-name="Target"]').getBoundingClientRect()))`));
  await page.send("Input.dispatchMouseEvent", { type: "mousePressed", x, y, button: "right", buttons: 2, clickCount: 1 });
  await page.waitFor(`document.querySelector(".xt-menu-item")`, { what: "the menu" });
  await page.send("Input.dispatchMouseEvent", { type: "mouseReleased", x: x + 8, y: y + 8, button: "right", buttons: 0, clickCount: 1 });
  await page.click({ selector: ".xt-menu-item", text: "Two" });
  await page.waitFor(`document.querySelector('[data-name="Target"]').textContent.trim() === "Two"`, { what: "the choice" });
});

test("a menu too tall for the window opens next to its button, scrolling", { skip }, async () => {
  // MNU-38: below the button if there is more room there, else above it;
  // either way it starts at the button, not at the window's edge.
  const page = await pageWith(`create button "Many"
set the style of button "Many" to "menu"
set the menuMode of button "Many" to "pulldown"
repeat with i = 1 to 200
put "Item " & i & return after t
end repeat
delete the last char of t
set the text of button "Many" to t
set the rect of button "Many" to "20,40,140,64"
create button "Low"
set the style of button "Low" to "menu"
set the menuMode of button "Low" to "pulldown"
set the text of button "Low" to t
set the rect of button "Low" to "160,300,280,324"
hide message box`);
  const gap = (name) => page.eval(`(() => { const b = document.querySelector('[data-name="${name}"]').getBoundingClientRect(); const m = document.querySelector(".xt-menu").getBoundingClientRect(); return JSON.stringify({ below: Math.round(m.top - b.bottom), above: Math.round(b.top - m.bottom), scrolls: m.height < document.querySelector(".xt-menu").scrollHeight }); })()`);
  await page.click('[data-name="Many"]');
  await page.waitFor(`document.querySelector(".xt-menu-item")`, { what: "the menu" });
  const high = JSON.parse(await gap("Many"));
  assert.ok(high.scrolls && high.below >= 0 && high.below <= 4, JSON.stringify(high));
  await page.key("Escape");
  await page.eval(`document.querySelector('[data-name="Low"]').scrollIntoView({ block: "end" })`);
  await page.click('[data-name="Low"]');
  await page.waitFor(`document.querySelector(".xt-menu-item")`, { what: "the low menu" });
  const low = JSON.parse(await gap("Low"));
  assert.ok(low.scrolls && ((low.below >= 0 && low.below <= 4) || (low.above >= 0 && low.above <= 4)), JSON.stringify(low));
});

test("a menu with more items than it shows has arrows that scroll it", { skip }, async () => {
  // MNU-33, BTN-13.
  const page = await pageWith(`create button "Many"
set the style of button "Many" to "menu"
set the menuMode of button "Many" to "option"
repeat with i = 1 to 30
put "Item " & i & return after t
end repeat
delete the last char of t
set the text of button "Many" to t
set the menuLines of button "Many" to 5
set the rect of button "Many" to "20,20,140,44"
hide message box`);
  await page.click(".xt-button");
  const shown = (side) => page.eval(`!document.querySelector(".xt-menu-more-${side}").hidden`);
  await page.waitFor(`document.querySelector(".xt-menu-more-down")`, { what: "the arrow" });
  assert.deepEqual([await shown("up"), await shown("down")], [false, true]);
  // The mouse on the lower arrow: it scrolls by itself, to the end.
  const at = JSON.parse(await page.eval(`JSON.stringify((({ left, top, width, height }) => [left + width / 2, top + height / 2])(document.querySelector(".xt-menu-more-down > div").getBoundingClientRect()))`));
  await page.send("Input.dispatchMouseEvent", { type: "mouseMoved", x: at[0], y: at[1] });
  await page.waitFor(`document.querySelector(".xt-menu-more-down").hidden`, { what: "the end of the menu" });
  assert.equal(await shown("up"), true);
  // The keys keep the item chosen clear of the arrows.
  await page.eval(`[...document.querySelectorAll(".xt-menu-item")].at(-1).focus()`);
  for (let i = 0; i < 12; i++) await page.key("ArrowUp");
  const clear = `(() => { const r = document.activeElement.getBoundingClientRect(); const a = document.querySelector(".xt-menu-more-up > div").getBoundingClientRect(); return document.activeElement.textContent.includes("Item 18") && r.top >= a.bottom - 1; })()`;
  await page.waitFor(clear, { what: "item 18, below the upper arrow" });
  // The lower arrow is back under the mouse, which hasn't moved: it stays.
  await new Promise((r) => setTimeout(r, 600));
  assert.equal(await page.eval(clear), true, "scrolled away from the item chosen with the keys");
  await page.click({ selector: ".xt-menu-item", text: "Item 18" });
  await page.waitFor(`document.querySelector(".xt-button").textContent.startsWith("Item 18")`, { what: "the choice" });
});

test("a pulldown menu button is rounded with a triangle, or flat without its border", { skip }, async () => {
  // MNU-49: with a border, a button with a triangle; with showBorder false or
  // no borderWidth, flat, as a menubar's title is (MNU-21).
  const page = await pageWith(`
repeat for each item tName in "File,Flat,Zero"
  create button tName
  set the style of button tName to "menu"
  set the text of button tName to "Open" & return & "Close"
end repeat
set the rect of button "File" to "20,20,120,44"
set the rect of button "Flat" to "140,20,220,44"
set the rect of button "Zero" to "240,20,320,44"
set the showBorder of button "Flat" to false
set the borderWidth of button "Zero" to 0
create group "Bar"
create button "Edit" in group "Bar"
set the style of button "Edit" to "menu"
set the text of button "Edit" to "Undo"
set the menubar of this stack to "Bar"
`);
  await page.waitFor(`document.querySelector(".xt-top .xt-menubar-item")`, { what: "the window's menubar" });
  const look = JSON.parse(
    await page.eval(`JSON.stringify(["File", "Flat", "Zero"].map((name) => {
      const b = document.querySelector('.xt-top .xt-button[data-name="' + name + '"]');
      const s = getComputedStyle(b);
      const clear = "rgba(0, 0, 0, 0)";
      return [b.textContent, s.borderTopLeftRadius, s.borderTopColor === clear, s.backgroundColor === clear,
        b.querySelectorAll(".xt-pulldown-arrow").length];
    }))`),
  );
  assert.deepEqual(look, [
    ["File", "6px", false, false, 1],
    ["Flat", "0px", true, true, 0],
    ["Zero", "0px", true, true, 0],
  ]);
  const bar = JSON.parse(
    await page.eval(`JSON.stringify((() => {
      const box = (s) => document.querySelector('.xt-top .xt-button[data-name="File"] ' + s).getBoundingClientRect();
      const title = document.querySelector(".xt-top .xt-menubar-item");
      return [box(".xt-pulldown-arrow").left >= box(".xt-pulldown-label").right, box(".xt-pulldown-arrow").width,
        getComputedStyle(title).borderTopLeftRadius, title.querySelectorAll(".xt-pulldown-arrow").length];
    })())`),
  );
  assert.deepEqual(bar, [true, 20, "0px", 0]);
  if (process.env.XT_SHOT) {
    const { data } = await page.send("Page.captureScreenshot", { format: "png" });
    writeFileSync(`${process.env.XT_SHOT}-pulldown-button.png`, Buffer.from(data, "base64"));
  }
  await page.click('.xt-top .xt-button[data-name="File"]');
  await page.waitFor(`document.querySelector(".xt-menu-item")`, { what: "the menu" });
});

test("dragging the title bar moves the window", { skip }, async () => {
  const page = await pageWith(`
set the rect of this stack to "100,100,300,200"
set the script of this stack to "on moveStack; put the rect of me; end moveStack"
`);
  await page.drag(".xt-titlebar", 40, 25);
  await waitForMessage(page, "140,125,340,225");
});

test("the grab bar under the screen resizes it", { skip }, async () => {
  const page = await pageWith(`
create button "Size"
set the rect of button "Size" to "20,20,140,48"
set the script of button "Size" to "on mouseUp; put item 4 of the screenRect; end mouseUp"
`);
  const before = await page.eval(`document.getElementById("screen-view").clientHeight`);
  await page.drag("#screen-grip", 0, 100);
  const after = await page.eval(`document.getElementById("screen-view").clientHeight`);
  assert.equal(after, before + 100);
  // The engine hears the new size.
  await page.click('.xt-button[data-name="Size"]');
  await waitForMessage(page, String(after));
  // A double-click goes back to the usual height (and forgets the saved one).
  await page.eval(`document.getElementById("screen-grip").dispatchEvent(new MouseEvent("dblclick", { bubbles: true }))`);
  assert.equal(await page.eval(`document.getElementById("screen-view").clientHeight`), before);
});

test("the close button asks closeStackRequest first", { skip }, async () => {
  const page = await pageWith(`
set the script of this stack to "on closeStackRequest; put refused; end closeStackRequest"
`);
  await page.click(".xt-close");
  await waitForMessage(page, "refused");
  // The put showed the Message Box palette (MSG-3); the stack is still open.
  assert.equal(await page.eval(`document.querySelectorAll(".xt-window:not(.xt-mode-palette)").length`), 1, "still open");
});

test("minimize sends a window to the taskbar and back", { skip }, async () => {
  const page = await pageWith(`set the label of this stack to "Main"`);
  await page.click(".xt-minimize");
  await page.click({ selector: ".xt-task", text: "Main" });
  await page.waitFor(`document.querySelectorAll(".xt-window").length === 1 && !document.querySelector(".xt-taskbar")`, {
    what: "the window back",
  });
});

test("the screen's corner says the engine runs", { skip }, async () => {
  // WEB-2: in the bottom right of the screen, once the page has loaded.
  const page = await pageWith(`put "ready"`);
  await waitForMessage(page, "ready");
  const at = JSON.parse(
    await page.eval(`(() => {
      const s = document.getElementById("screen-view").getBoundingClientRect();
      const c = document.getElementById("engine-state").getBoundingClientRect();
      return JSON.stringify({ text: document.getElementById("engine-state").textContent, right: s.right - c.right, bottom: s.bottom - c.bottom });
    })()`),
  );
  assert.match(at.text, /^libreXTalk.* running$/);
  assert.ok(at.right >= 0 && at.right < 20 && at.bottom >= 0 && at.bottom < 20, JSON.stringify(at));
});

test("an answer dialog is answered by clicking its button", { skip }, async () => {
  // This script waits for the dialog, so don't wait for it to finish.
  const page = await browser.open(autorunPage('answer "Pick one" with "A" or "B"\nput it'));
  await page.click({ selector: "dialog button", text: "B" });
  await waitForMessage(page, "B");
  assert.deepEqual(await messages(page), ["B"]);
});

test("answer error shows a picture beside its prompt (DLG-5)", { skip }, async () => {
  const page = await browser.open(autorunPage('answer error "Wrong" with "OK"\nanswer "Plain" with "Fine"\nput "done"'));
  const dialog = () => page.eval(`(() => {
    const d = document.querySelector("dialog[open]"), i = d?.querySelector("img"), p = d?.querySelector(".prompt");
    const r = i?.getBoundingClientRect();
    return JSON.stringify([p?.textContent, i?.alt, i?.naturalWidth, r && r.right <= p.getBoundingClientRect().left]);
  })()`);
  await page.waitFor(`document.querySelector("dialog[open] img")?.complete`, { what: "the picture" });
  assert.deepEqual(JSON.parse(await dialog()), ["Wrong", "error", 32, true]);
  if (process.env.XT_SHOT) {
    const { data } = await page.send("Page.captureScreenshot", { format: "png" });
    writeFileSync(process.env.XT_SHOT, Buffer.from(data, "base64"));
  }
  await page.click({ selector: "dialog button", text: "OK" });
  await page.waitFor(`document.querySelector("dialog[open] .prompt")?.textContent === "Plain"`, { what: "the next" });
  assert.deepEqual(JSON.parse(await dialog()), ["Plain", null, null, null]);
  await page.click({ selector: "dialog button", text: "Fine" });
  await waitForMessage(page, "done");
});

test("a modal stack blocks the rest and its opener waits for it", { skip }, async () => {
  const page = await pageWith(`
create button "Behind"
set the rect of button "Behind" to "20,20,140,48"
set the script of button "Behind" to "on mouseUp; put behind; end mouseUp"
create stack "Ask"
set the rect of this stack to "200,150,420,260"
create button "OK"
set the rect of button "OK" to "120,60,200,88"
set the script of button "OK" to "on mouseUp; close this stack; end mouseUp"
go stack "Untitled"
put "before"
modal stack "Ask"
put "after"
`);
  await page.waitFor(`document.getElementById("status").textContent.includes("modal")`, { what: "the waiting status" });
  // Windows behind the modal one are inert: a click there does nothing.
  await page.click({ selector: ".xt-button", text: "Behind" }).catch(() => {});
  await page.click({ selector: ".xt-button", text: "OK" });
  await waitForMessage(page, "after");
  assert.deepEqual(await messages(page), ["before", "after"]);
  await page.waitFor(`!document.querySelector(".xt-mode-modal")`, { what: "the modal window to close" });
});

test("a named key alone chooses its menu item, but not while typing (MNU-42)", { skip }, async () => {
  const page = await pageWith(`
create menu "Fun"
put "Hello/F2,Away/Tab" into menu "Fun"
set the script of button "Fun" of group "Menubar" to "on menuPick p; put picked && p; end menuPick"
create field "Typing"
set the rect of field "Typing" to "10,10,200,40"
`);
  const press = async (key, code, vk) => {
    await page.send("Input.dispatchKeyEvent", { type: "rawKeyDown", key, code, windowsVirtualKeyCode: vk });
    await page.send("Input.dispatchKeyEvent", { type: "keyUp", key, code, windowsVirtualKeyCode: vk });
  };
  await press("F2", "F2", 113);
  await waitForMessage(page, "picked Hello");
  // In a field, Tab is the field's: no menu item is chosen.
  await page.click('[data-name="Typing"]');
  await press("Tab", "Tab", 9);
  // An F key still is the item's.
  await press("F2", "F2", 113);
  for (let i = 0; i < 80 && (await messages(page)).filter((m) => m === "picked Hello").length < 2; i++) {
    await new Promise((r) => setTimeout(r, 50));
  }
  const said = await messages(page);
  assert.equal(said.filter((m) => m === "picked Hello").length, 2, String(said));
  assert.ok(!said.includes("picked Away"), "Tab stays with the field");
});

test("a menu shortcut key chooses its item", { skip }, async () => {
  const page = await pageWith(`
create menu "Fun"
put "Hello/H" into menu "Fun"
set the script of button "Fun" of group "Menubar" to "on menuPick p; put picked && p; end menuPick"
`);
  await page.send("Input.dispatchKeyEvent", { type: "keyDown", key: "h", code: "KeyH", modifiers: 2 });
  await page.send("Input.dispatchKeyEvent", { type: "keyUp", key: "h", code: "KeyH", modifiers: 2 });
  await waitForMessage(page, "picked Hello");
});

test("the systemAppearance follows the browser's color scheme", { skip }, async () => {
  const page = await pageWith(`put the systemAppearance`);
  await waitForMessage(page, "light");
});

test("messages sent later arrive on the page", { skip }, async () => {
  const page = await pageWith(`
set the script of this card to "on tick n; put tick && n; if n < 2 then send (tick && n + 1) to me in 100 milliseconds; end tick"
send "tick 1" to this card in 100 milliseconds
`);
  await waitForMessage(page, "tick 1");
  await waitForMessage(page, "tick 2");
});

test("the page gives the engine the browser's selection color", { skip }, async () => {
  const page = await pageWith(`create field "F"\nput the effective hiliteColor of field "F"`);
  await page.waitFor(`(window.xtUi?.puts ?? []).length > 0`);
  const [shown] = await messages(page);
  // The browser's Highlight color, whatever this browser uses, as a script
  // reads a theme color: r,g,b, without its alpha (THM-7).
  const highlight = await page.eval(`(() => {
    const s = document.createElement("span"); s.style.colorScheme = "light"; s.style.color = "Highlight";
    document.body.append(s); const c = getComputedStyle(s).color; s.remove(); return c; })()`);
  const [r, g, b] = highlight.match(/[\d.]+/g).map(Number);
  assert.equal(shown, [r, g, b].map((n) => Math.floor(n)).join(","));
  // The card itself is still drawn with the built-in theme.
  assert.ok(await page.eval(`document.querySelector(".xt-card").style.background !== ""`));
});

test("switching the browser to dark redraws and sends systemAppearanceChanged", { skip }, async () => {
  const page = await pageWith(`set the script of this card to "on systemAppearanceChanged; put the effective stackAppearance of me; end systemAppearanceChanged"`);
  const card = `document.querySelector(".xt-card").style.background`;
  const before = await page.eval(card);
  await page.send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-color-scheme", value: "dark" }] });
  await waitForMessage(page, "dark");
  await page.waitFor(`${card} !== ${JSON.stringify(before)}`, { what: "the card to redraw dark" });
  assert.match(await page.eval(`document.querySelector(".xt-window").className`), /xt-dark/);
});

test("pressing and entering a button send mouseDown and mouseEnter before mouseUp", { skip }, async () => {
  const page = await pageWith(`
create button "B"
set the rect of button "B" to "20,20,140,48"
set the script of button "B" to "on mouseEnter; put enter; end mouseEnter" & return & "on mouseDown; put down && the mouse; end mouseDown" & return & "on mouseUp; put up && the clickLoc; end mouseUp"
`);
  await page.click(".xt-button");
  await page.waitFor(`(window.xtUi?.puts ?? []).some((m) => m.startsWith("up "))`, {
    what: "mouseUp",
  });
  const shown = await messages(page);
  assert.deepEqual(shown.slice(0, 2), ["enter", "down down"]);
  // The click was in the middle of the button, card-relative: about 80,34.
  const [x, y] = shown[2].slice(3).split(",").map(Number);
  assert.ok(Math.abs(x - 80) <= 2 && Math.abs(y - 34) <= 2, shown[2]);
});

test("an autoHilite button shows itself pressed while the mouse is down", { skip }, async () => {
  const page = await pageWith(`
create button "Plain"
set the rect of button "Plain" to "20,20,140,48"
create button "Still"
set the rect of button "Still" to "20,60,140,88"
set the autoHilite of button "Still" to false
`);
  const background = (name) =>
    page.eval(`getComputedStyle(document.querySelector('.xt-button[data-name="${name}"]')).backgroundColor`);
  const centre = (name) =>
    page.eval(`(() => { const r = document.querySelector('.xt-button[data-name="${name}"]').getBoundingClientRect(); return [r.x + r.width / 2, r.y + r.height / 2]; })()`);
  for (const [name, changes] of [["Plain", true], ["Still", false]]) {
    const before = await background(name);
    const [x, y] = await centre(name);
    await page.send("Input.dispatchMouseEvent", { type: "mouseMoved", x, y });
    await page.mouse("mousePressed", x, y);
    const pressed = await background(name);
    await page.mouse("mouseReleased", x, y);
    assert.equal(pressed !== before, changes, `${name}: ${before} -> ${pressed}`);
    assert.equal(await background(name), before, `${name} after release`);
  }
});

test("a keyDown handler can refuse keys, and passed keys are typed", { skip }, async () => {
  const page = await pageWith(`
create field "F"
set the rect of field "F" to "20,20,220,80"
set the script of field "F" to "on keyDown k; if k is a number then exit keyDown; pass keyDown; end keyDown" & return & "on closeField; put closed && me; end closeField"
create button "Read"
set the rect of button "Read" to "20,100,140,128"
set the script of button "Read" to "on mouseUp; put field 1; end mouseUp"
`);
  await page.click(".xt-field");
  for (const key of ["a", "1", "b", "2"]) await page.key(key);
  await page.waitFor(`document.querySelector(".xt-field").value === "ab"`, { what: "only letters typed" });
  await page.click(".xt-button");
  await waitForMessage(page, "ab");
  // Leaving a changed field sends closeField (`me` as a value is the
  // field's text).
  assert.deepEqual(await messages(page), ["closed ab", "ab"]);
});

test("the right arrow goes to the next card, and a stack can take the keys", { skip }, async () => {
  const page = await pageWith(`
create card "Two"
go first card
`);
  await page.eval(`document.activeElement?.blur()`);
  await page.key("ArrowRight");
  await page.waitFor(`document.querySelector(".xt-card")?.dataset.ref === "card id 3 of stack id 1"`, { what: "card Two" });
});

test("Tab moves between fields unless tabKey is refused", { skip }, async () => {
  const page = await pageWith(`
create field "A"
set the rect of field "A" to "20,20,200,50"
create field "B"
set the rect of field "B" to "20,60,200,90"
set the script of field "B" to "on tabKey; put stay; end tabKey"
`);
  await page.click({ selector: ".xt-field", text: "" });
  await page.key("Tab");
  await page.waitFor(`document.activeElement === document.querySelectorAll(".xt-field")[1]`, { what: "focus in B" });
  await page.key("Tab");
  await waitForMessage(page, "stay");
  assert.ok(await page.eval(`document.activeElement === document.querySelectorAll(".xt-field")[1]`), "B kept the focus");
});

test("the page says how text wraps, where it is, and the color under the mouse", { skip }, async () => {
  // TXT-9, SEL-21, EVT-26.
  const page = await pageWith(`
create field "F"
set the rect of field "F" to "20,20,120,200"
put "alpha beta gamma delta epsilon" & return & return & "last" into field "F"
create graphic "Red"
set the style of graphic "Red" to "rectangle"
set the rect of graphic "Red" to "200,20,300,120"
set the filled of graphic "Red" to true
set the backColor of graphic "Red" to "255,0,0"
put the formattedText of field "F" into tText
set the text of field "F" to empty
set the formattedText of field "F" to tText
put replaceText(tText, return, "/")
put replaceText(the text of field "F", return, "/")
find "last"
put the foundLoc into tLast
find "beta"
put (item 2 of tLast - item 2 of the foundLoc > 30) && (the foundLoc is within the rect of field "F")
set the script of graphic "Red" to "on mouseUp; put the mouseColor; end mouseUp"
put "set up"`);
  await waitForMessage(page, "set up");
  const said = JSON.parse(await page.eval("JSON.stringify(window.xtUi.puts)"));
  const wrapped = said.find((m) => m.includes("///"));
  assert.match(wrapped, /^alpha beta.*\/.*epsilon\/\/\/\/last$/, JSON.stringify(said));
  assert.ok(wrapped.split("////")[0].includes("/"), wrapped);
  assert.ok(said.includes("alpha beta gamma delta epsilon//last"), "unwrapped again");
  assert.ok(said.includes("true true"), JSON.stringify(said));
  await page.click('[data-name="Red"]');
  await waitForMessage(page, "255,0,0");
});

test("flushEvents drops the clicks and keys made while a script runs", { skip }, async () => {
  // EVT-24.
  const page = await pageWith(`
create button "Slow"
set the rect of button "Slow" to "20,20,120,50"
set the script of button "Slow" to "on mouseUp; put began; wait 700 milliseconds; get flushEvents(all); put slow && done; end mouseUp"
create button "Other"
set the rect of button "Other" to "20,60,120,90"
set the script of button "Other" to "on mouseUp; put other; end mouseUp"
set the script of this card to "on keyDown k; put key && k; end keyDown"
put "set up"`);
  await waitForMessage(page, "set up");
  await page.click('[data-name="Slow"]');
  await waitForMessage(page, "began");
  await page.click('[data-name="Other"]');
  await page.key("z");
  await waitForMessage(page, "slow done");
  // What comes after it is told.
  await page.click('[data-name="Other"]');
  await waitForMessage(page, "other");
  await page.key("y");
  await waitForMessage(page, "key y");
  const said = JSON.parse(await page.eval("JSON.stringify(window.xtUi.puts)"));
  assert.equal(said.filter((m) => m === "other").length, 1, JSON.stringify(said));
  assert.ok(!said.includes("key z"), JSON.stringify(said));
});

test("flushEvents keeps what is clicked after it in a window opened later", { skip }, async () => {
  // EVT-24: each window's clock starts when it opens, so with the main
  // page's a click in this one would be as old as the page is.
  const url = autorunPage(`wait 1 second
create stack "Player"
create button "Stop" in card 1 of stack "Player"
set the rect of button "Stop" of card 1 of stack "Player" to 20,20,120,50
set the script of button "Stop" of card 1 of stack "Player" to "on mouseUp; get flushEvents(all); put stopped; end mouseUp"
create button "Play" in card 1 of stack "Player"
set the rect of button "Play" of card 1 of stack "Player" to 20,90,120,120
set the script of button "Play" of card 1 of stack "Player" to "on mouseDown; put played; end mouseDown"
go stack "Player"
put "set up"`);
  const file = fileURLToPath(url.replace(/#.*/, ""));
  writeFileSync(file, readFileSync(file, "utf8").replace("<head>", `<head><script>
    window.xtNativeApp = { key: "k", menus: "", windows: true };
    window.ipc = { postMessage(text) {
      let req;
      try { req = JSON.parse(text); } catch { return; }
      if (req.op === "window") queueMicrotask(() => xtNative.reply(req.id, { ok: true, value: {
        x: 0, y: 0, frame: "0,0,0,0", screens: [{ rect: "0,0,1600,1000", working: "0,25,1600,960", scale: 2 }],
      } }));
    } };
  </script>`));
  const page = await browser.open(url);
  await waitForMessage(page, "set up");
  const { targetInfos } = await browser.send("Target.getTargets");
  const { targetId } = targetInfos.find((t) => t.type === "page" && t.title === "Player");
  const { sessionId } = await browser.send("Target.attachToTarget", { targetId, flatten: true });
  const win = new page.constructor(browser, sessionId);
  await win.send("Runtime.enable");
  await win.click('[data-name="Stop"]');
  await waitForMessage(page, "stopped");
  await win.click('[data-name="Play"]');
  await waitForMessage(page, "played");
});

test("a windowShape cuts the window out, and a system window is in front", { skip }, async () => {
  // WIN-54, WIN-55.
  const page = await pageWith(`
create image "Hole"
set the rect of image "Hole" to "0,0,100,80"
set the svgXML of image "Hole" to "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 100 80'><circle cx='50' cy='40' r='40'/></svg>"
set the windowShape of this stack to the id of image "Hole"
create stack "Float"
set the systemWindow of stack "Float" to true
put "set up"`);
  await waitForMessage(page, "set up");
  await page.waitFor(`document.querySelector(".xt-window.xt-shaped .xt-card")`, { what: "the shaped window" });
  const look = JSON.parse(await page.eval(`JSON.stringify((() => {
    const w = document.querySelector(".xt-window.xt-shaped");
    const s = getComputedStyle(w.querySelector(".xt-card"));
    return { mask: (s.maskImage || s.webkitMaskImage).slice(0, 9), size: s.maskSize || s.webkitMaskSize, bar: w.querySelector(".xt-titlebar").hidden, modes: [...document.querySelectorAll(".xt-window")].map((x) => x.className) };
  })())`));
  assert.equal(look.mask, 'url("data');
  assert.equal(look.size, "100px 80px");
  assert.equal(look.bar, true);
  assert.match(look.modes.at(-1), /xt-mode-palette/);
});

test("a tab group is one stop for Tab, and the arrows go through it", { skip }, async () => {
  // GRP-8.
  const page = await pageWith(`
create field "Before"
set the rect of field "Before" to "20,20,200,45"
create group "G"
repeat with i = 1 to 3
  create field ("G" & i) in group "G"
  set the rect of field ("G" & i) to 20, 30 + 30 * i, 200, 55 + 30 * i
end repeat
set the tabGroupBehavior of group "G" to true
create field "After"
set the rect of field "After" to "20,160,200,185"
put "set up"`);
  await waitForMessage(page, "set up");
  const at = (name) => page.waitFor(`document.activeElement?.dataset.name === "${name}"`, { what: `focus in ${name}` });
  await page.click('[data-name="Before"]');
  await page.key("Tab");
  await at("G1");
  await page.key("ArrowDown");
  await at("G2");
  await page.key("ArrowLeft");
  await at("G1");
  await page.key("ArrowUp");
  await at("G3");
  await page.key("Tab");
  await at("After");
  await page.key("Tab", { shift: true });
  await at("G1");
});

test("a key with Command, Control, or Option held sends its own message", { skip }, async () => {
  // KEY-14: to the field, or the card; Command's is Control's off a Mac.
  const page = await pageWith(`
create field "F"
set the rect of field "F" to "20,20,200,45"
set the script of this card to "on commandKeyDown k; put cmd && k; end commandKeyDown" & return & "on optionKeyDown k; put opt && k; if k is not q then pass optionKeyDown; end optionKeyDown"
put "set up"`);
  await waitForMessage(page, "set up");
  const command = process.platform === "darwin" ? { meta: true } : { ctrl: true };
  await page.key("j", command);
  await waitForMessage(page, "cmd j");
  await page.click('[data-name="F"]');
  await page.key("x", { alt: true });
  await waitForMessage(page, "opt x");
  await page.waitFor(`document.querySelector('[data-name="F"]').value === "x"`, { what: "the character typed" });
  await page.key("q", { alt: true });
  await waitForMessage(page, "opt q");
  assert.equal(await page.eval(`document.querySelector('[data-name="F"]').value`), "x", "a refused character isn't typed");
});

test("a menu button's title is beside it, and its mouse button opens it", { skip }, async () => {
  // BTN-22, BTN-21, LFD-6.
  const page = await pageWith(`
create button "Size"
set the style of button "Size" to "menu"
set the menuMode of button "Size" to "option"
set the text of button "Size" to "Small" & return & "Large"
set the rect of button "Size" to "20,20,220,44"
set the titleWidth of button "Size" to 60
create button "Right"
set the style of button "Right" to "menu"
set the menuMode of button "Right" to "popup"
set the text of button "Right" to "One" & return & "Two"
set the rect of button "Right" to "20,60,120,84"
set the menuMouseButton of button "Right" to 3
create field "L"
set the rect of field "L" to "20,100,200,160"
put "a" & return & "b" into field "L"
set the lockText of field "L" to true
set the listBehavior of field "L" to true
set the threeDHilite of field "L" to true
set the hilitedLine of field "L" to 2
put "set up"`);
  await waitForMessage(page, "set up");
  const box = JSON.parse(await page.eval(`JSON.stringify((() => {
    const r = (s) => { const b = document.querySelector(s).getBoundingClientRect(); return [Math.round(b.left), Math.round(b.width)]; };
    return { button: r('[data-name="Size"]'), title: r(".xt-menu-title"), text: document.querySelector(".xt-menu-title").textContent };
  })())`));
  assert.equal(box.button[1], 140);
  assert.equal(box.text, "Size");
  assert.ok(Math.abs(box.title[0] + 60 - box.button[0]) <= 1, JSON.stringify(box));
  if (process.env.XT_SHOT) {
    const { data } = await page.send("Page.captureScreenshot", { format: "png" });
    writeFileSync(`${process.env.XT_SHOT}-titled.png`, Buffer.from(data, "base64"));
  }
  const hilited = JSON.parse(await page.eval(`JSON.stringify((() => { const s = getComputedStyle(document.querySelector(".xt-hilited")); return [s.backgroundColor, s.boxShadow]; })())`));
  assert.equal(hilited[0], "rgba(0, 0, 0, 0)");
  assert.match(hilited[1], /inset/);
  await page.click('[data-name="Right"]');
  assert.equal(await page.eval(`document.querySelectorAll(".xt-menu").length`), 0, "the left button doesn't open it");
  await page.eval(`document.querySelector('[data-name="Right"]').dispatchEvent(new MouseEvent("contextmenu", { bubbles: true, cancelable: true, button: 2, clientX: 60, clientY: 70 }))`);
  await page.waitFor(`document.querySelectorAll(".xt-menu").length === 1`, { what: "the menu" });
});

test("button styles are drawn as HyperCard drew them", { skip }, async () => {
  // BTN-4: a transparent button has no border; an oval one is round; a
  // shadow button has a shadow.
  const page = await pageWith(`
create button "T"
set the style of button "T" to "transparent"
create button "O"
set the style of button "O" to "oval"
set the rect of button "O" to "20,60,120,100"
create button "S"
set the style of button "S" to "shadow"
set the rect of button "S" to "20,110,120,140"
`);
  await page.waitFor(`document.querySelectorAll(".xt-top .xt-button").length === 3`, { what: "three buttons" });
  const look = await page.eval(`JSON.stringify([...document.querySelectorAll(".xt-top .xt-button")].map((b) => {
    const s = getComputedStyle(b);
    return [s.borderTopColor, s.borderTopLeftRadius, s.boxShadow];
  }))`);
  const [t, o, sh] = JSON.parse(look);
  assert.equal(t[0], "rgba(0, 0, 0, 0)", "transparent: no border");
  assert.equal(o[1], "50%", "oval: round");
  assert.notEqual(sh[2], "none", "shadow: a shadow");
});

test("a button that isn't opaque draws no background", { skip }, async () => {
  // BTN-5: as in OpenXTalk, whatever its backColor; opaque again, it does.
  const page = await pageWith(`
create button "H"
set the style of button "H" to "transparent"
set the backgroundColor of button "H" to "70,70,78"
set the opaque of button "H" to false
create button "P"
set the style of button "P" to "transparent"
set the rect of button "P" to "20,60,120,100"
set the backgroundColor of button "P" to "70,70,78"
set the opaque of button "P" to true
`);
  await page.waitFor(`document.querySelectorAll(".xt-top .xt-button").length === 2`, { what: "two buttons" });
  const look = await page.eval(`JSON.stringify([...document.querySelectorAll(".xt-top .xt-button")].map((b) => getComputedStyle(b).backgroundColor))`);
  const [h, p] = JSON.parse(look);
  assert.equal(h, "rgba(0, 0, 0, 0)", "not opaque: nothing behind it");
  assert.equal(p, "rgb(70, 70, 78)", "opaque: its backColor");
});

test("a double-click sends mouseDoubleDown and mouseDoubleUp", { skip }, async () => {
  // EVT-9: the second press and release of a double-click, in place of
  // mouseDown and mouseUp.
  const page = await pageWith(`
create button "B"
set the rect of button "B" to "20,20,120,50"
set the script of button "B" to "on mouseDown; put down; end mouseDown" & return & "on mouseUp; put up; end mouseUp" & return & "on mouseDoubleDown; put dbldown; end mouseDoubleDown" & return & "on mouseDoubleUp; put dblup; end mouseDoubleUp"
`);
  const b = JSON.parse(await page.eval(`JSON.stringify(document.querySelector(".xt-top .xt-button").getBoundingClientRect())`));
  for (const n of [1, 2]) {
    await page.send("Input.dispatchMouseEvent", { type: "mousePressed", x: b.x + 30, y: b.y + 10, button: "left", clickCount: n });
    await page.send("Input.dispatchMouseEvent", { type: "mouseReleased", x: b.x + 30, y: b.y + 10, button: "left", clickCount: n });
  }
  await waitForMessage(page, "dblup");
  const said = JSON.parse(await page.eval(`JSON.stringify(window.xtUi.puts)`));
  assert.deepEqual(said.slice(-4), ["down", "up", "dbldown", "dblup"]);
});

test("the doubleClickDelta says how near the second click must be", { skip }, async () => {
  // EVT-30
  const page = await pageWith(`
create button "B"
set the rect of button "B" to "20,20,120,50"
set the script of button "B" to "on mouseUp; put up; end mouseUp" & return & "on mouseDoubleUp; put dblup; end mouseDoubleUp"
`);
  const b = JSON.parse(await page.eval(`JSON.stringify(document.querySelector(".xt-top .xt-button").getBoundingClientRect())`));
  const twice = async (apart) => {
    for (const n of [0, 1]) {
      await page.send("Input.dispatchMouseEvent", { type: "mousePressed", x: b.x + 30 + n * apart, y: b.y + 10, button: "left", clickCount: 1 });
      await page.send("Input.dispatchMouseEvent", { type: "mouseReleased", x: b.x + 30 + n * apart, y: b.y + 10, button: "left", clickCount: 1 });
    }
  };
  const said = (count) => page.waitFor(`window.xtUi.puts.length >= ${count} && JSON.stringify(window.xtUi.puts)`, { what: `${count} messages` });
  await twice(20); // farther than 4 pixels
  await said(2);
  await page.eval(`new Promise((done) => setTimeout(done, 600))`);
  await twice(3);
  assert.deepEqual(JSON.parse(await said(4)), ["up", "up", "up", "dblup"]);
});

test("the button tool draws a new button", { skip }, async () => {
  // TL-3: a drag makes one with the rect it covered; a click one of the
  // kind's size; the tool stays.
  const page = await pageWith(`
set the grid to false
set the script of this card to "on newButton; put the rect of the target; end newButton"
choose button tool
`);
  await page.waitFor(`!!document.querySelector(".xt-top .xt-creating")`, { what: "drawing mode" });
  const box = JSON.parse(await page.eval(`JSON.stringify(document.querySelector(".xt-top .xt-card").getBoundingClientRect())`));
  const drag = async (x1, y1, x2, y2) => {
    await page.send("Input.dispatchMouseEvent", { type: "mousePressed", x: box.x + x1, y: box.y + y1, button: "left", clickCount: 1 });
    for (let i = 1; i <= 4; i++) await page.send("Input.dispatchMouseEvent", { type: "mouseMoved", x: box.x + x1 + ((x2 - x1) * i) / 4, y: box.y + y1 + ((y2 - y1) * i) / 4, button: "left", buttons: 1 });
    await page.send("Input.dispatchMouseEvent", { type: "mouseReleased", x: box.x + x2, y: box.y + y2, button: "left", clickCount: 1 });
  };
  await drag(20, 30, 120, 60);
  await waitForMessage(page, "20,30,121,61");
  await drag(200, 100, 200, 100);
  await waitForMessage(page, "149,89,251,111");
  await page.waitFor(`document.querySelectorAll(".xt-top .xt-card .xt-button").length === 2`, { what: "two buttons" });
});

test("the browse hand, the spray can, and the paint bucket are OXTide's icons as cursors", { skip }, async () => {
  // TL-15: on the development page the browse tool shows the hand over the
  // card, and the spray and bucket tools their icons; the brush keeps its
  // shape (PNT-23).
  const card = `getComputedStyle(document.querySelector(".xt-top .xt-card")).cursor`;
  const seen = {};
  for (const tool of ["browse", "spray", "bucket", "brush"]) {
    const page = await pageWith(`choose ${tool} tool\nput "ready"`);
    await waitForMessage(page, "ready");
    await page.waitFor(`/data:image/.test(${card})`, { what: `the ${tool} tool's cursor` });
    seen[tool] = await page.eval(card);
  }
  for (const tool of ["browse", "spray", "bucket"]) assert.match(seen[tool], /data:image\/svg/, tool);
  assert.equal(new Set([seen.browse, seen.spray, seen.bucket]).size, 3);
  assert.doesNotMatch(seen.brush, /data:image\/svg/);
});

test("a button drawn again between press and release still gets one mouseUp", { skip }, async () => {
  // EVT-22: as a hover border does in Safari, which then sends no click.
  const page = await pageWith(`create button "Go"
set the rect of button "Go" to 20,20,120,44
set the script of button "Go" to "on mouseDown; set the label of me to " & quote & "pressed" & quote & "; end mouseDown" & return & "on mouseUp; put " & quote & "up" & quote & "; end mouseUp"
put "ready"`);
  await waitForMessage(page, "ready");
  const r = JSON.parse(await page.eval(`JSON.stringify(document.querySelector('[data-name="Go"]').getBoundingClientRect())`));
  const [x, y] = [r.x + r.width / 2, r.y + r.height / 2];
  await page.send("Input.dispatchMouseEvent", { type: "mouseMoved", x, y });
  await page.send("Input.dispatchMouseEvent", { type: "mousePressed", x, y, button: "left", buttons: 1, clickCount: 1 });
  await page.waitFor(`document.querySelector('[data-name="Go"]').textContent.includes("pressed")`, { what: "the redraw" });
  await page.send("Input.dispatchMouseEvent", { type: "mouseReleased", x, y, button: "left", buttons: 0, clickCount: 1 });
  await waitForMessage(page, "up");
  await new Promise((r) => setTimeout(r, 400));
  assert.equal(JSON.parse(await page.eval(`JSON.stringify(window.xtUi.puts)`)).filter((m) => m === "up").length, 1);
});

test("one click on a list field sends one mouseUp, though choosing the line redraws it", { skip }, async () => {
  // TRV-1 found it: the redraw left the click's own mouseUp sent as well.
  const page = await pageWith(`
create field "L"
set the rect of field "L" to 20,20,260,180
set the lockText of field "L" to true
set the listBehavior of field "L" to true
put "one" & return & "two" into field "L"
set the script of field "L" to "on mouseUp; put the hilitedLine of me; end mouseUp"
put "ready"
`);
  await waitForMessage(page, "ready");
  const box = JSON.parse(await page.eval(`JSON.stringify(document.querySelector(".xt-top .xt-field").getBoundingClientRect())`));
  for (const type of ["mouseMoved", "mousePressed", "mouseReleased"]) {
    await page.send("Input.dispatchMouseEvent", { type, x: box.x + 30, y: box.y + 8, button: type === "mouseMoved" ? "none" : "left", buttons: type === "mousePressed" ? 1 : 0, clickCount: 1 });
  }
  await new Promise((r) => setTimeout(r, 800));
  assert.deepEqual(JSON.parse(await page.eval(`JSON.stringify(window.xtUi?.puts)`)), ["ready", "1"]);
});

test("an arrayEditor unfolds an array with a click and tells what was chosen", { skip }, async () => {
  // TRV-1, with real clicks: a click on an array's row unfolds it and
  // chooses it; a second click folds it again.
  const page = await pageWith(`
create arrayEditor "T"
set the rect of arrayEditor "T" to 20,20,260,180
set the script of arrayEditor "T" to "on hiliteChanged; put the hilitedElement of me; end hiliteChanged"
put 1 into tA["a"]["x"]
put 2 into tA["b"]
set the arrayData of arrayEditor "T" to tA
put "ready"
`);
  await waitForMessage(page, "ready");
  const row = `document.querySelector(".xt-top .xt-field")`;
  const text = `(${row}.innerText || "").replace(/\\u00a0/g, " ")`;
  const box = JSON.parse(await page.eval(`JSON.stringify(${row}.getBoundingClientRect())`));
  const click = async () => {
    for (const type of ["mouseMoved", "mousePressed", "mouseReleased"]) {
      await page.send("Input.dispatchMouseEvent", { type, x: box.x + 30, y: box.y + 8, button: type === "mouseMoved" ? "none" : "left", buttons: type === "mousePressed" ? 1 : 0, clickCount: 1 });
    }
  };
  await click();
  await page.waitFor(`/▾ a/.test(${text}) && /x\\s+1/.test(${text})`, { what: "the array unfolded" });
  await waitForMessage(page, "a");
  // Past the doubleClickInterval: a double-click would edit the key.
  await new Promise((r) => setTimeout(r, 900));
  await click();
  await page.waitFor(`/▸ a/.test(${text}) && !/x\\s+1/.test(${text})`, { what: "the array folded" });
});

test("Caps Lock shows a precise crosshair while painting, and the brush's shape again without it", { skip }, async () => {
  // PNT-24
  const page = await pageWith(`choose brush tool\nput "ready"`);
  await waitForMessage(page, "ready");
  const card = `getComputedStyle(document.querySelector(".xt-top .xt-card")).cursor`;
  await page.waitFor(`/data:image/.test(${card})`, { what: "the brush's shape" });
  const key = (on) => page.eval(`document.dispatchEvent(new KeyboardEvent("keydown", { key: "CapsLock", modifierCapsLock: ${on} }))`);
  await key(true);
  await page.waitFor(`${card} === "crosshair"`, { what: "the crosshair" });
  await key(false);
  await page.waitFor(`/data:image/.test(${card})`, { what: "the brush's shape again" });
});

test("the pen tool draws a path point by point, curved where a press is dragged, with the pen as cursor", { skip }, async () => {
  // PEN-1, PEN-2.
  const page = await pageWith(`
set the grid to false
set the style of the templateGraphic to "path"
choose graphic tool
set the script of this card to "on newGraphic; put the svgPath of the target; end newGraphic"
put "ready"
`);
  await waitForMessage(page, "ready");
  await page.click('[aria-label="Close Message Box"]');
  await page.waitFor(`!!document.querySelector(".xt-top .xt-creating.xt-pen")`, { what: "pen drawing mode" });
  const cursor = await page.eval(`getComputedStyle(document.querySelector(".xt-top .xt-card")).cursor`);
  assert.match(cursor, /data:image\/svg/, cursor);
  const box = JSON.parse(await page.eval(`JSON.stringify(document.querySelector(".xt-top .xt-card").getBoundingClientRect())`));
  const at = (type, x, y, buttons = 0) =>
    page.send("Input.dispatchMouseEvent", { type, x: box.x + x, y: box.y + y, button: type === "mouseMoved" && !buttons ? "none" : "left", buttons, clickCount: 1 });
  const click = async (x, y) => {
    await at("mouseMoved", x, y);
    await at("mousePressed", x, y, 1);
    await at("mouseReleased", x, y);
  };
  await click(60, 60);
  // A press dragged: a smooth point.
  await at("mouseMoved", 160, 60);
  await at("mousePressed", 160, 60, 1);
  await at("mouseMoved", 190, 90, 1);
  await at("mouseReleased", 190, 90);
  await click(100, 140);
  await at("mouseMoved", 80, 150);
  await page.waitFor(`document.querySelectorAll(".xt-new-part").length === 1`, { what: "the path so far" });
  // Closed at its first point.
  await click(60, 60);
  await page.waitFor(`document.querySelectorAll(".xt-top .xt-graphic[data-ref]").length === 1 && !document.querySelector(".xt-new-part")`, { what: "the path made" });
  // Curves reach and leave the smooth point (its handle behind mirrors the
  // one dragged out), then a line home, closed.
  const said = (await messages(page)).find((m) => m.startsWith("M"));
  assert.equal(said, "M60,60 C60,60 130,30 160,60 C190,90 100,140 100,140 L60,60 Z");
});

test("the graphic tool draws a polygon corner by corner, and a curve by hand", { skip }, async () => {
  // TL-10: shown as it is drawn; a double click ends a polygon, the first
  // corner closes it, Escape drops it.
  const page = await pageWith(`
set the grid to false
set the style of the templateGraphic to "polygon"
choose graphic tool
create button "Next"
set the rect of button "Next" to 300,10,380,40
put "ready"
`);
  await waitForMessage(page, "ready");
  await page.click('[aria-label="Close Message Box"]');
  await page.waitFor(`!!document.querySelector(".xt-top .xt-creating")`, { what: "drawing mode" });
  const box = JSON.parse(await page.eval(`JSON.stringify(document.querySelector(".xt-top .xt-card").getBoundingClientRect())`));
  const at = (type, x, y, buttons = 0) =>
    page.send("Input.dispatchMouseEvent", { type, x: box.x + x, y: box.y + y, button: type === "mouseMoved" && !buttons ? "none" : "left", buttons, clickCount: 1 });
  const click = async (x, y) => {
    await at("mouseMoved", x, y);
    await at("mousePressed", x, y, 1);
    await at("mouseReleased", x, y);
  };
  const kept = `document.querySelectorAll(".xt-top .xt-graphic[data-ref]").length`;
  const none = `!document.querySelector(".xt-new-part")`;
  const size = `(() => { const e = [...document.querySelectorAll(".xt-top .xt-graphic[data-ref]")].at(-1); return [e.offsetLeft, e.offsetTop, e.offsetWidth, e.offsetHeight].join(); })()`;
  for (const [x, y] of [[50, 50], [150, 50], [150, 120]]) await click(x, y);
  await at("mouseMoved", 60, 130);
  await page.waitFor(`document.querySelectorAll(".xt-new-part").length === 1`, { what: "the polygon so far" });
  assert.equal(await page.eval(kept), 0, "none is made yet");
  await click(150, 120);
  await page.waitFor(`${kept} === 1 && ${none}`, { what: "the polygon" });
  const [l, t, w, h] = (await page.eval(size)).split(",").map(Number);
  assert.ok(Math.abs(l - 50) <= 2 && Math.abs(t - 50) <= 2 && Math.abs(w - 101) <= 4 && Math.abs(h - 71) <= 4, `${[l, t, w, h]}`);
  // Closed at its first corner.
  for (const [x, y] of [[200, 50], [260, 50], [230, 100], [200, 50]]) await click(x, y);
  await page.waitFor(`${kept} === 2 && ${none}`, { what: "the closed one" });
  // Dropped.
  for (const [x, y] of [[60, 200], [120, 200]]) await click(x, y);
  await page.key("Escape");
  await page.waitFor(none, { what: "the dropped one to go" });
  assert.equal(await page.eval(kept), 2);
  // A press on a control begins none: it is selected.
  await click(340, 25);
  await page.waitFor(`!!document.querySelector(".xt-top .xt-selected")`, { what: "the button selected" });
  await at("mouseMoved", 360, 90);
  assert.equal(await page.eval(none), true);
});

test("a Label Field from the Tools palette can't be typed into until it is unlocked (TL-26)", { skip }, async () => {
  const page = await pageWith(`set the topLeft of this stack to 560,160
open stack "tools.xtstack.html"
palette stack "Tools"
put ready
`);
  await waitForMessage(page, "ready");
  await page.click('[aria-label="Close Message Box"]');
  const at = async (q) => JSON.parse(await page.eval(`(() => { const b = ${q}; b.scrollIntoView({ block: "nearest" }); const r = b.getBoundingClientRect(); return JSON.stringify([r.x + r.width / 2, r.y + r.height / 2]); })()`));
  const press = async ([x, y], clickCount = 1) => {
    await page.mouse("mousePressed", x, y, { clickCount });
    await page.mouse("mouseReleased", x, y, { clickCount });
  };
  const tool = (key) => `document.querySelector('.xt-button[data-name="${key}"]')`;
  // A double-click on the tool puts one on the card in front.
  const button = await at(tool("labelfield"));
  await press(button);
  await press(button, 2);
  const field = `document.querySelector(".xt-top .xt-card .xt-field[data-ref]")`;
  await page.waitFor(`!!${field}`, { what: "the label field" });
  const text = `(${field}.value ?? ${field}.textContent)`;
  await press(await at(tool("browse")));
  await page.waitFor(`!document.querySelector(".xt-top .xt-editing, .xt-top .xt-creating")`, { what: "the Browse tool" });
  await press(await at(field));
  await page.send("Input.insertText", { text: "Z" });
  await new Promise((r) => setTimeout(r, 300));
  assert.equal(await page.eval(text), "Label:");
  assert.equal(await page.eval(`getComputedStyle(${field}).textAlign`), "right");
  // BTN-20: a new default button says so.
  await press(await at(tool("defaultbutton")));
  await press(await at(tool("defaultbutton")), 2);
  await page.waitFor(`[...document.querySelectorAll(".xt-top .xt-card .xt-button")].some((b) => b.textContent === "Default")`, { what: "the default button's label" });
});

test("Polygon and Curve picked in the Tools palette draw as such", { skip }, async () => {
  // TL-10, the way a person does it: one shape after another, each picked
  // with the mouse, with no script in between.
  const page = await pageWith(`set the topLeft of this stack to 690,160
set the grid to false
open stack "tools.xtstack.html"
palette stack "Tools"
put ready
`);
  await waitForMessage(page, "ready");
  await page.click('[aria-label="Close Message Box"]');
  const win = `[...document.querySelectorAll(".xt-window")].find((w) => w.querySelector(".xt-title")?.textContent === "Tools")`;
  const mouse = (type, x, y, buttons = 0) =>
    page.send("Input.dispatchMouseEvent", { type, x, y, button: type === "mouseMoved" && !buttons ? "none" : "left", buttons, clickCount: type === "mouseMoved" ? 0 : 1 });
  const click = async (x, y) => {
    await mouse("mouseMoved", x, y);
    await mouse("mousePressed", x, y, 1);
    await mouse("mouseReleased", x, y);
  };
  const pick = async (name) => {
    const r = JSON.parse(await page.eval(`(() => { const b = (${win}).querySelector('.xt-button[data-name="${name}"]'); b.scrollIntoView({ block: "nearest" }); return JSON.stringify(b.getBoundingClientRect()); })()`));
    await click(r.x + r.width / 2, r.y + r.height / 2);
    await page.waitFor(`!["rgba(0, 0, 0, 0)", "transparent"].includes(getComputedStyle((${win}).querySelector('.xt-button[data-name="${name}"]')).backgroundColor)`, { what: `${name} lit` });
  };
  const shapes = `[...document.querySelectorAll(".xt-top .xt-card .xt-graphic[data-ref]")]`;
  const card = async () => JSON.parse(await page.eval(`JSON.stringify(document.querySelector(".xt-top .xt-card").getBoundingClientRect())`));
  const done = (n, what) => page.waitFor(`${shapes}.length === ${n} && !document.querySelector(".xt-new-part")`, { what });
  // Right, down, and back left: a straight line from end to end would be
  // 10 pixels wide and 60 high.
  const route = [[60, 60], [160, 60], [160, 120], [70, 120]];
  const drag = async (dy) => {
    const b = await card();
    const at = (p) => [b.x + p[0], b.y + p[1] + dy];
    await mouse("mouseMoved", ...at(route[0]));
    await mouse("mousePressed", ...at(route[0]), 1);
    for (let i = 1; i < route.length; i++) {
      for (let k = 1; k <= 5; k++) {
        const [p, q] = [route[i - 1], route[i]];
        await mouse("mouseMoved", ...at([p[0] + ((q[0] - p[0]) * k) / 5, p[1] + ((q[1] - p[1]) * k) / 5]), 1);
      }
    }
    await mouse("mouseReleased", ...at(route.at(-1)));
  };
  const width = () => page.eval(`${shapes}.at(-1).offsetWidth`);
  await pick("rectangle");
  await drag(0);
  await done(1, "the rectangle");
  await pick("polygon");
  const b = await card();
  for (const [x, y] of [...route, route.at(-1)]) await click(b.x + x, b.y + y + 70);
  await done(2, "the polygon");
  assert.ok((await width()) >= 98, `the polygon is ${await width()} wide`);
  await pick("curve");
  await drag(140);
  await done(3, "the curve");
  assert.ok((await width()) >= 98, `the curve is ${await width()} wide`);
  // A line is still straight, from the press to the release.
  await pick("line");
  await drag(210);
  await done(4, "the line");
  assert.ok((await width()) <= 20, `the line is ${await width()} wide`);
  // TL-11: a polygon still open is kept when Browse or Edit is picked, with
  // no corner where the palette was clicked.
  const start = async (dy) => {
    const b = await card();
    for (const [x, y] of route.slice(0, 3)) await click(b.x + x + 150, b.y + y + dy);
    await page.waitFor(`!!document.querySelector(".xt-new-part")`, { what: "the open polygon" });
  };
  let made = 4;
  for (const tool of ["browse", "pointer"]) {
    await pick("polygon");
    await start(70 * (made - 4));
    await pick(tool);
    await done(++made, `the polygon kept by ${tool}`);
    const w = await width();
    assert.ok(w >= 98 && w <= 106, `${tool}: ${w} wide`);
  }
  // Command- or Option-click ends it, and goes back to Edit with the shape
  // selected; with a curve, that only goes back to Edit.
  const lit = (name) => `!["rgba(0, 0, 0, 0)", "transparent"].includes(getComputedStyle((${win}).querySelector('.xt-button[data-name="${name}"]')).backgroundColor)`;
  const option = async (x, y) => {
    const b = await card();
    const at = { x: b.x + x, y: b.y + y, button: "left", clickCount: 1, modifiers: 1 };
    await page.send("Input.dispatchMouseEvent", { ...at, type: "mousePressed", buttons: 1 });
    await page.send("Input.dispatchMouseEvent", { ...at, type: "mouseReleased", buttons: 0 });
  };
  await pick("polygon");
  await start(140);
  await option(180, 30);
  await done(++made, "the polygon kept by Option");
  await page.waitFor(`!(${lit("polygon")}) && ${lit("pointer")} && !!document.querySelector(".xt-top .xt-selected")`, { what: "Edit, with it selected" });
  await pick("curve");
  await option(180, 30);
  await page.waitFor(`!(${lit("curve")}) && ${lit("pointer")}`, { what: "Edit after the curve" });
  await done(made, "no more shapes");
  // The paint polygon is kept too.
  // Its section of the palette starts closed.
  const header = JSON.parse(await page.eval(`(() => { const h = (${win}).querySelector('[data-name="hdr paint"]'); h.scrollIntoView({ block: "nearest" }); return JSON.stringify(h.getBoundingClientRect()); })()`));
  await click(header.x + header.width / 2, header.y + header.height / 2);
  await page.waitFor(`(${win}).querySelector('.xt-button[data-name="ppolygon"]')?.offsetHeight > 0`, { what: "the Paint section open" });
  await pick("ppolygon");
  const images = `document.querySelectorAll(".xt-top .xt-card .xt-image[data-ref]").length`;
  const b2 = await card();
  for (const [x, y] of [[230, 270], [290, 270], [290, 310]]) await click(b2.x + x, b2.y + y);
  await pick("browse");
  await page.waitFor(`${images} === 1`, { what: "the painted polygon" });
});

test("markers, dashes, and square ends are drawn as set", { skip }, async () => {
  // GRC-15, GRC-31: the pixels a person sees.
  const page = await pageWith(`create graphic "M"
set the style of graphic "M" to "polygon"
set the points of graphic "M" to "40,40" & return & "140,40" & return & "140,100"
set the markerPoints of graphic "M" to "-6,-6" & return & "-6,6" & return & "6,6" & return & "6,-6" & return & "-6,-6"
set the borderColor of graphic "M" to "red"
set the hiliteColor of graphic "M" to "blue"
set the markerFilled of graphic "M" to true
set the markerDrawn of graphic "M" to true
create graphic "D"
set the rect of graphic "D" to 40,150,240,200
set the foreColor of graphic "D" to "0,128,0"
set the lineSize of graphic "D" to 10
set the capStyle of graphic "D" to "butt"
set the dashes of graphic "D" to "20,20"
put ready
`);
  await waitForMessage(page, "ready");
  await page.click('[aria-label="Close Message Box"]');
  const box = JSON.parse(await page.eval(`JSON.stringify(document.querySelector(".xt-top .xt-card").getBoundingClientRect())`));
  const shot = await page.send("Page.captureScreenshot", { format: "png", clip: { x: box.x, y: box.y, width: 260, height: 220, scale: 1 } });
  const colors = JSON.parse(await page.eval(`new Promise((done) => { const i = new Image(); i.onload = () => { const c = document.createElement("canvas"); [c.width, c.height] = [260, 220]; const x = c.getContext("2d"); x.drawImage(i, 0, 0, 260, 220); done(JSON.stringify([[40, 36], [40, 46], [140, 104], [50, 155], [70, 155], [90, 155]].map(([a, b]) => [...x.getImageData(a, b, 1, 1).data].slice(0, 3)))); }; i.src = "data:image/png;base64,${shot.data}"; })`));
  const name = ([r, g, b]) => (r > 180 && g < 90 && b < 90 ? "red" : b > 130 && r < 140 && g < 140 ? "blue" : g > 100 && r < 60 && b < 60 ? "green" : "other");
  assert.deepEqual(colors.map(name), ["red", "blue", "red", "green", "other", "green"], JSON.stringify(colors));
});

test("an image is drawn as a pattern", { skip }, async () => {
  // PAT-3: a card, a box, a polygon, a path, and a line, filled with an
  // image of 8 by 8, half red and half blue, that is shown twice as large.
  const page = await pageWith(`create image "P"
set the rect of image "P" to 200,0,208,8
put empty into tData
repeat with i = 0 to 63
  if i mod 8 < 4 then put numToByte(255) & numToByte(255) & numToByte(0) & numToByte(0) after tData
  else put numToByte(255) & numToByte(0) & numToByte(0) & numToByte(255) after tData
end repeat
set the imageData of image "P" to tData
set the lockLoc of image "P" to true
set the rect of image "P" to 200,0,216,16
hide image "P"
repeat with i = 1 to 4
  create graphic ("G" & i)
  set the lineSize of graphic i to 0
  set the backPattern of graphic i to the id of image "P"
end repeat
set the rect of graphic 1 to 22,40,62,80
set the style of graphic 2 to "polygon"
set the points of graphic 2 to "82,40" & return & "122,40" & return & "122,80" & return & "82,80" & return & "82,40"
set the svgPath of graphic 3 to "M0,0H10V10H0Z"
set the rect of graphic 3 to 142,40,182,80
set the backPattern of graphic 4 to empty
set the lineSize of graphic 4 to 20
set the forePattern of graphic 4 to the id of image "P"
set the rect of graphic 4 to 202,40,242,80
create graphic "Black"
set the lineSize of graphic "Black" to 0
set the rect of graphic "Black" to 244,40,258,80
set the backPattern of graphic "Black" to 12
set the backPattern of this card to the id of image "P"
put ready
`);
  await waitForMessage(page, "ready");
  await page.click('[aria-label="Close Message Box"]');
  const box = JSON.parse(await page.eval(`JSON.stringify(document.querySelector(".xt-top .xt-card").getBoundingClientRect())`));
  const shot = await page.send("Page.captureScreenshot", { format: "png", clip: { x: box.x, y: box.y, width: 260, height: 100, scale: 1 } });
  // At 2 and 6 pixels into each, and 10 and 14, where it comes again.
  const seen = JSON.parse(await page.eval(`new Promise((done) => { const i = new Image(); i.onload = () => { const c = document.createElement("canvas"); [c.width, c.height] = [260, 100]; const x = c.getContext("2d"); x.drawImage(i, 0, 0, 260, 100); const at = (a) => { const [r, , b] = x.getImageData(a, 60, 1, 1).data; return r > 200 && b < 60 ? "red" : b > 200 && r < 60 ? "blue" : r + "," + b; }; done(JSON.stringify([...[0, 22, 82, 142, 202].map((a) => [2, 6, 10, 14].map((n) => at(a + n)).join(" ")), at(250)])); }; i.src = "data:image/png;base64,${shot.data}"; })`));
  // And MetaCard's pattern 12, all black (PAT-5).
  assert.deepEqual(seen, [...Array(5).fill("red blue red blue"), "0,0"]);
});

test("a field's and a button's forePattern or foreGradient fills their text", { skip }, async () => {
  // PAT-7: an image of 8 by 8, all red, as the text of a white field and
  // of a button; the field's face stays white.
  const page = await pageWith(`create image "P"
set the rect of image "P" to 300,0,308,8
put empty into tData
repeat 64 times
  put numToByte(255) & numToByte(255) & numToByte(0) & numToByte(0) after tData
end repeat
set the imageData of image "P" to tData
hide image "P"
create field "F"
set the rect of field "F" to 20,40,220,100
set the backColor of field "F" to "white"
set the textSize of field "F" to 40
set the textStyle of field "F" to "bold"
put "MMMM" into field "F"
set the forePattern of field "F" to the id of image "P"
create button "B"
set the rect of button "B" to 20,110,220,140
set the forePattern of button "B" to the id of image "P"
-- GRD-9: a foreGradient, all red, fills text too; laid over a backGradient
create field "G"
set the rect of field "G" to 20,150,220,210
set the textSize of field "G" to 40
set the textStyle of field "G" to "bold"
put "MMMM" into field "G"
set the foreGradient["ramp"] of field "G" to "0,255,0,0" & return & "1,255,0,0"
set the backGradient["ramp"] of field "G" to "0,255,255,255" & return & "1,255,255,255"
-- and wins over a forePattern (all blue here)
create image "Q"
set the rect of image "Q" to 300,20,308,28
put empty into tData
repeat 64 times
  put numToByte(255) & numToByte(0) & numToByte(0) & numToByte(255) after tData
end repeat
set the imageData of image "Q" to tData
hide image "Q"
set the forePattern of field "G" to the id of image "Q"
put ready
`);
  await waitForMessage(page, "ready");
  await page.click('[aria-label="Close Message Box"]');
  const css = JSON.parse(await page.eval(`JSON.stringify(["F", "B", "G"].map((n) => { const s = getComputedStyle(document.querySelector('[data-name="' + n + '"]')); return [s.backgroundClip, s.color]; }))`));
  for (const [clip, color] of css) {
    assert.match(clip, /^text,/);
    assert.equal(color, "rgba(0, 0, 0, 0)");
  }
  // The gradient field's background has its own layers after the text's.
  assert.ok(css[2][0].split(",").length >= 2, css[2][0]);
  await new Promise((r) => setTimeout(r, 300));
  for (const name of ["F", "G"]) {
    const box = JSON.parse(await page.eval(`JSON.stringify(document.querySelector('[data-name="${name}"]').getBoundingClientRect())`));
    const shot = await page.send("Page.captureScreenshot", { format: "png", clip: { x: box.x, y: box.y, width: box.width, height: box.height, scale: 1 } });
    const [red, white] = JSON.parse(await page.eval(`new Promise((done) => { const i = new Image(); i.onload = () => { const c = document.createElement("canvas"); [c.width, c.height] = [i.width, i.height]; const x = c.getContext("2d"); x.drawImage(i, 0, 0); const d = x.getImageData(0, 0, c.width, c.height).data; let red = 0, white = 0; for (let k = 0; k < d.length; k += 4) { if (d[k] > 200 && d[k + 1] < 60 && d[k + 2] < 60) red++; else if (d[k] > 240 && d[k + 1] > 240 && d[k + 2] > 240) white++; } done(JSON.stringify([red, white])); }; i.src = "data:image/png;base64,${shot.data}"; })`));
    assert.ok(red > 200, `${name}: red text pixels: ${red}`);
    assert.ok(white > red, `${name}: white face pixels: ${white}`);
  }
});

test("edges, shadows, and focus rings are drawn with patterns", { skip }, async () => {
  // PRT-20, PAT-6: MetaCard's patterns would do, but plain colors are
  // easier to tell apart: four images of 8 by 8, each one color.
  const page = await pageWith(`put "255,0,0;0,0,255;0,255,0;0,255,255" into tColors
set the itemDelimiter to ";"
repeat with i = 1 to 4
  put item i of tColors into tColor
  set the itemDelimiter to comma
  create image ("P" & i)
  set the rect of image ("P" & i) to 200,0,208,8
  put empty into tData
  repeat 64 times
    put numToByte(255) & numToByte(item 1 of tColor) & numToByte(item 2 of tColor) & numToByte(item 3 of tColor) after tData
  end repeat
  set the imageData of image ("P" & i) to tData
  hide image ("P" & i)
  set the itemDelimiter to ";"
end repeat
set the itemDelimiter to comma
create button "B"
create field "F"
create graphic "G"
create group "R"
create field "Flat"
set the backColor of graphic "G" to "white"
set the opaque of graphic "G" to true
repeat with i = 1 to 5
  put item i of "B,F,G,R,Flat" into tName
  set the rect of control tName to (20 + 50 * (i - 1)),40,(60 + 50 * (i - 1)),80
  set the showBorder of control tName to true
  set the borderWidth of control tName to 4
  set the topPattern of control tName to the id of image "P1"
  set the bottomPattern of control tName to the id of image "P2"
  set the borderPattern of control tName to the id of image "P3"
  set the shadowPattern of control tName to the id of image "P4"
end repeat
set the threeD of field "Flat" to false
set the shadow of field "Flat" to true
set the focusPattern of field "F" to the id of image "P4"
create field "Size"
set the text of field "Size" to "Wide"
put the formattedHeight of field "Size" into tPlain
set the shadow of field "Size" to true
put "taller by" && the formattedHeight of field "Size" - tPlain
delete field "Size"
put ready
`);
  // PRT-21: a field's formatted size has its shadow in it.
  await waitForMessage(page, "taller by 4");
  await waitForMessage(page, "ready");
  await page.click('[aria-label="Close Message Box"]');
  const box = JSON.parse(await page.eval(`JSON.stringify(document.querySelector(".xt-top .xt-card").getBoundingClientRect())`));
  const look = async (points) => {
    const shot = await page.send("Page.captureScreenshot", { format: "png", clip: { x: box.x, y: box.y, width: 280, height: 100, scale: 1 } });
    return JSON.parse(await page.eval(`new Promise((done) => { const i = new Image(); i.onload = () => { const c = document.createElement("canvas"); [c.width, c.height] = [280, 100]; const x = c.getContext("2d"); x.drawImage(i, 0, 0, 280, 100); const names = { "255,0,0": "top", "0,0,255": "bottom", "0,255,0": "border", "0,255,255": "shadow" }; done(JSON.stringify(${JSON.stringify(points)}.map(([a, b]) => { const p = [...x.getImageData(a, b, 1, 1).data].slice(0, 3).map((v) => (v > 200 ? 255 : v < 60 ? 0 : v)).join(); return names[p] ?? "-"; }))); }; i.src = "data:image/png;base64,${shot.data}"; })`));
  };
  // Left, top, right, bottom, the middle, and where a shadow would be.
  const sides = (n) => { const l = 20 + 50 * n; return [[l + 1, 60], [l + 20, 41], [l + 38, 60], [l + 20, 78], [l + 30, 70], [l + 42, 60]]; };
  const raised = ["top", "top", "bottom", "bottom", "-", "-"];
  const sunken = ["bottom", "bottom", "top", "top", "-", "-"];
  assert.deepEqual(await look(sides(0)), raised, "the button");
  assert.deepEqual(await look(sides(1)), sunken, "the field");
  assert.deepEqual(await look(sides(2)), raised, "the graphic");
  assert.deepEqual(await look(sides(3)), sunken, "the group");
  assert.deepEqual(await look(sides(4)), ["border", "border", "shadow", "shadow", "-", "-"], "the flat field");
  assert.deepEqual(await look([[254, 60], [240, 74]]), ["border", "border"], "the flat field, smaller by its shadow");
  // The focus ring is outside the field, while it has the focus.
  assert.deepEqual(await look([[69, 60], [111, 60]]), ["-", "-"]);
  await page.eval(`document.querySelector('.xt-top [data-name="F"]').focus()`);
  assert.deepEqual(await look([[69, 60], [111, 60], [71, 60]]), ["shadow", "shadow", "bottom"]);
});

test("printing lays the cards out on pages, as text, and prints nothing else", { skip }, async () => {
  // PRN-1 to PRN-4. Chrome makes the PDF; no print dialog opens.
  const page = await pageWith(`set the rect of this stack to 100,100,300,200
set the backColor of this card to "255,0,0"
create field "F"
set the rect of field "F" to 20,20,180,60
put "Printed words" into field "F"
create card "two"
create button "Go"
set the rect of button "Go" to 10,10,90,40
set the script of button "Go" to "on mouseUp; set the printTitle to " & quote & "My Job" & quote & "; open printing; print card 1; print card 2; print break; print card 1 from 0,0 to 100,50 into 72,72,472,272; close printing; put " & quote & "printed" & quote & " && the result; end mouseUp"
put ready
`);
  await waitForMessage(page, "ready");
  await page.eval(`window.print = () => { window.printedAs = document.title; }`);
  await page.click('.xt-card [data-ref^="button id"]');
  await waitForMessage(page, "printed ");
  assert.equal(await page.eval(`printedAs`), "My Job");
  assert.notEqual(await page.eval(`document.title`), "My Job");
  // On the screen the pages aren't seen.
  assert.equal(await page.eval(`document.getElementById("xt-print").offsetHeight`), 0);
  await page.send("Emulation.setEmulatedMedia", { media: "print" });
  const shown = JSON.parse(await page.eval(`JSON.stringify([...document.body.children].filter((e) => e.getClientRects().length).map((e) => e.id))`));
  assert.deepEqual(shown, ["xt-print"]);
  const cards = JSON.parse(await page.eval(`JSON.stringify([...document.querySelectorAll(".xt-sheet")].map((s) => { const p = s.getBoundingClientRect(); return [...s.querySelectorAll(".xt-print-card")].map((c) => { const r = c.getBoundingClientRect(); return [r.left - p.left, r.top - p.top, r.width, r.height].map((n) => Math.round(n * 0.75)); }); }))`));
  assert.deepEqual(cards, [[[72, 72, 200, 100], [308, 72, 200, 100]], [[72, 72, 400, 200]]]);
  // The field, 160 wide on the card, is 160 points on paper.
  assert.equal(await page.eval(`Math.round(document.querySelector(".xt-print-card .xt-field").getBoundingClientRect().width * 0.75)`), 160);
  await page.send("Emulation.setEmulatedMedia", { media: "" });
  const { data } = await page.send("Page.printToPDF", { preferCSSPageSize: true, printBackground: true });
  const pdf = Buffer.from(data, "base64").toString("latin1");
  assert.equal(pdf.match(/\/Type\s*\/Page\b(?!s)/g).length, 2, "two pages");
  assert.match(pdf, /\/MediaBox\s*\[\s*0 0 612 79[12]/);
  // A font in it: the words are text, not a picture.
  assert.match(pdf, /\/Type\s*\/Font\b/);
  // Done: the pages go.
  await page.eval(`window.dispatchEvent(new Event("afterprint"))`);
  assert.equal(await page.eval(`!!document.getElementById("xt-print")`), false);
});

test("open printing to pdf writes a PDF file, a picture for each page", { skip }, async () => {
  // PRN-6: no dialog opens, and the page doesn't change.
  const page = await pageWith(`set the rect of this stack to 100,100,300,200
set the backColor of this card to "255,0,0"
create field "F"
set the rect of field "F" to 20,20,180,60
put "Printed words" into field "F"
set the printPaperOrientation to landscape
put "Çédille" into tInfo["Title"]
open printing to pdf "cards.pdf" with options tInfo
print this card
print break
print break
print this card into 100,100,500,300
close printing
put "pdf:" & the result
put url "binfile:cards.pdf" into tData
put base64Encode(tData) into tText
replace return with empty in tText
put "data:" & tText
put "done"
`);
  await waitForMessage(page, "done");
  const said = await messages(page);
  assert.equal(said.find((m) => m.startsWith("pdf:")), "pdf:");
  const file = Buffer.from(said.find((m) => m.startsWith("data:")).slice(5), "base64");
  const text = file.toString("latin1");
  assert.match(text, /^%PDF-1\.4\n/);
  assert.match(text, /\/Count 3 /);
  assert.equal(text.match(/\/MediaBox \[0 0 792 612\]/g).length, 3);
  assert.match(text, /\/Title <FEFF00C700E9/);
  // Every object is where the table says.
  const table = Number(/startxref\n(\d+)/.exec(text)[1]);
  const starts = [...text.slice(table).matchAll(/^(\d{10}) 00000 n $/gm)].map((m) => Number(m[1]));
  assert.equal(starts.length, 3 + 3 * 3);
  starts.forEach((at, i) => assert.ok(text.slice(at).startsWith(`${i + 1} 0 obj\n`), `object ${i + 1}`));
  // The pictures: the second page is blank, and has none.
  const pictures = [...text.matchAll(/\/Subtype \/Image \/Width (\d+) \/Height (\d+)[^>]*\/Length (\d+) >>\nstream\n/g)];
  assert.equal(pictures.length, 2);
  const pixels = pictures.map((m) => {
    const from = m.index + m[0].length;
    const [width, height] = [Number(m[1]), Number(m[2])];
    const data = inflateSync(file.subarray(from, from + Number(m[3])));
    assert.deepEqual([width, height, data.length], [2376, 1836, 2376 * 1836 * 3]);
    return (x, y) => [...data.subarray((y * 3 * width + x * 3) * 3, (y * 3 * width + x * 3) * 3 + 3)].join();
  });
  // In points: the paper, the card, and past the card.
  assert.deepEqual([[50, 50], [75, 75], [271, 171], [275, 175]].map(([x, y]) => pixels[0](x, y)), ["255,255,255", "255,0,0", "255,0,0", "255,255,255"]);
  assert.deepEqual([[95, 95], [105, 105], [495, 295], [505, 305]].map(([x, y]) => pixels[1](x, y)), ["255,255,255", "255,0,0", "255,0,0", "255,255,255"]);
});

test("printing in dark mode prints in light, unless the stack itself is dark", { skip }, async () => {
  // PRN-5.
  const page = await pageWith(`create field "F"
set the rect of field "F" to 20,20,180,60
put "words" into field "F"
create button "Go"
set the rect of button "Go" to 10,80,90,110
set the script of button "Go" to "on mouseUp; print this card; put the stackAppearance of this stack into a; set the stackAppearance of this stack to dark; put a & slash; end mouseUp"
put ready
`);
  await waitForMessage(page, "ready");
  await page.eval(`window.print = () => {}`);
  await page.send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-color-scheme", value: "dark" }] });
  await page.waitFor(`document.querySelector(".xt-window .xt-card [data-ref^='button']")?.closest(".xt-window").classList.contains("xt-dark")`, { what: "the page to go dark" });
  // How light a color is, from 0 to 255, on what is behind it.
  const light = (where, what) => page.eval(`(() => { let e = document.querySelector(${JSON.stringify(where)}); const read = (e) => getComputedStyle(e)[${JSON.stringify(what)}].match(/[\\d.]+/g).map(Number); let c = read(e); while (${JSON.stringify(what)} === "backgroundColor" && c[3] === 0 && e.parentElement) { e = e.parentElement; c = read(e); } return c[3] === 0 ? 255 : (c[0] + c[1] + c[2]) / 3; })()`);
  const print = async (want) => {
    await page.click('.xt-window .xt-card [data-ref^="button id"]');
    await waitForMessage(page, want);
    await page.send("Emulation.setEmulatedMedia", { media: "print", features: [{ name: "prefers-color-scheme", value: "dark" }] });
    const got = [];
    for (const part of [".xt-card", ".xt-field", ".xt-button"]) got.push([await light("#xt-print " + part, "backgroundColor"), await light("#xt-print " + part, "color")]);
    await page.send("Emulation.setEmulatedMedia", { media: "", features: [{ name: "prefers-color-scheme", value: "dark" }] });
    return got;
  };
  for (const [behind, text] of await print("system/")) assert.ok(behind > 200 && text < 100, `light: ${behind}, ${text}`);
  for (const [behind, text] of await print("dark/")) assert.ok(behind < 100 && text > 150, `dark: ${behind}, ${text}`);
});

test("quit in a web page asks, and Reload starts it again", { skip }, async () => {
  // QIT-3.
  const page = await pageWith(`create button "Leave"
set the script of button "Leave" to "on mouseUp" & return & "quit" & return & "end mouseUp"
put "ready"`);
  await waitForMessage(page, "ready");
  await page.eval(`window.sameLoad = true`);
  const press = (label) => page.eval(`[...document.querySelectorAll("dialog[open] button")].find((b) => b.textContent === "${label}").click()`);
  const leave = `[...document.querySelectorAll(".xt-button")].find((b) => b.textContent.trim() === "Leave")`;
  await page.eval(`${leave}.click()`);
  await page.waitFor(`/has quit/.test(document.querySelector("dialog[open]")?.textContent)`, { what: "the question" });
  await press("Not Now");
  await page.waitFor(`!document.querySelector("dialog[open]")`, { what: "the stack again" });
  // Its scripts still work, so it can quit again.
  await page.eval(`${leave}.click()`);
  await page.waitFor(`!!document.querySelector("dialog[open]")`, { what: "the question again" });
  // This page's stack isn't saved, which the browser would ask about.
  await page.eval(`xtWarnAboutUnsaved(false)`);
  await press("Reload");
  await page.waitFor(`!window.sameLoad && !!window.xtUi`, { what: "the page to load again", timeout: 10000 });
  await waitForMessage(page, "ready");
  await page.eval(`xtWarnAboutUnsaved(true)`);
});

test("a fullscreen stack fills the page each way, and Escape leaves it", { skip }, async () => {
  // WIN-50 to WIN-52. The screen is the page's; nothing covers the person's.
  const page = await pageWith(`set the rect of this stack to 100,100,300,200
set the script of this stack to "on resizeStack w, h; put w & comma & h; end resizeStack"
set the script of this card to "on escapeKey; if the cKeep of this stack then put 27 else pass escapeKey; end escapeKey"
set the cKeep of this stack to true
set the cModes of this stack to "noScale,letterbox,showAll,noBorder,exactFit"
create button "Go"
set the rect of button "Go" to 90,40,110,60
set the script of button "Go" to "on mouseUp; put the mouseLoc into p; get the cModes of this stack; set the fullscreenMode of this stack to item 1 of it; if the number of items of it is 1 then set the cKeep of this stack to false; delete item 1 of it; set the cModes of this stack to it; put p; end mouseUp"
set the fullscreen of this stack to true
put ready
`);
  await waitForMessage(page, "ready");
  await page.click('[aria-label="Close Message Box"]');
  const rect = (find) => page.eval(`JSON.stringify((() => { const r = document.querySelector(${JSON.stringify(find)}).getBoundingClientRect(); return [r.left, r.top, r.width, r.height]; })())`).then(JSON.parse);
  const CARD = '.xt-window[data-ref="stack id 1"] .xt-card';
  const [left, top, wide, high] = await rect(".xt-screen");
  const near = (got, want, what) => got.forEach((n, i) => assert.ok(Math.abs(n - want[i]) <= 2, `${what}: ${got} for ${want}`));
  near(await rect(CARD), [left, top, wide, high], "empty");
  assert.ok((await messages(page)).includes(`${Math.round(wide)},${Math.round(high)}`), "resizeStack has the new size");
  assert.equal(await page.eval(`document.querySelector(".xt-fullscreen .xt-titlebar").hidden`), true);
  // Escape stays with a handler that keeps it.
  await page.key("Escape");
  await waitForMessage(page, "27");
  assert.equal(await page.eval(`!!document.querySelector(".xt-fullscreen")`), true);
  const [x, y] = [wide / 200, high / 100];
  const around = (n, m = n) => [left + (wide - 200 * n) / 2, top + (high - 100 * m) / 2, 200 * n, 100 * m];
  for (const [mode, want] of [
    ["noscale", around(1)],
    ["letterbox", around(Math.min(x, y))],
    ["showall", around(Math.min(x, y))],
    ["noborder", around(Math.max(x, y))],
    ["exactfit", around(x, y)],
  ]) {
    await page.click('.xt-card [data-ref^="button id"]');
    await page.waitFor(`!!document.querySelector(".xt-full-${mode}")`, { what: mode });
    near(await rect(CARD), want, mode);
  }
  // The page changes size: the card fills it again, though no script ran.
  const size = (width, height) => page.send("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 1, mobile: false });
  const [iw, ih] = JSON.parse(await page.eval(`JSON.stringify([innerWidth, innerHeight])`));
  await size(iw - 200, ih - 100);
  await page.waitFor(`(() => { const a = document.querySelector(".xt-screen").getBoundingClientRect(), b = document.querySelector(${JSON.stringify(CARD)}).getBoundingClientRect(); return a.width < ${wide - 100} && Math.abs(a.width - b.width) <= 2 && Math.abs(a.height - b.height) <= 2; })()`, { what: "the card to follow the page" });
  await size(iw, ih);
  await page.waitFor(`Math.abs(document.querySelector(${JSON.stringify(CARD)}).getBoundingClientRect().width - ${wide}) <= 2`, { what: "the card to be as wide as before" });
  // exactFit: the middle of the page is the middle of the card.
  await page.eval(`window.xtUi.puts.length = 0`);
  await page.click('.xt-card [data-ref^="button id"]');
  await waitForMessage(page, "100,50");
  // A handler that passes Escape lets it leave.
  await page.key("Escape");
  await page.waitFor(`!document.querySelector(".xt-fullscreen")`, { what: "the window again" });
  near(await rect(CARD), [left + 100, top + 100, 200, 100], "the window's rect");
});

test("text is as far in from its rect as in OpenXTalk", { skip }, async () => {
  // MRG-2 (observed in OXT-Beyond 9.7.1, 2026-12-26): the margin, and what
  // the borderWidth is over 2; a field's is 4 less above and below.
  const page = await pageWith(`create field "Plain"
create field "Bare"
set the showBorder of field "Bare" to false
create field "Thick"
set the borderWidth of field "Thick" to 6
create field "Own"
set the margins of field "Own" to "20,10,6,5"
create button "Go"
create button "Far"
set the margins of button "Far" to "30,4,4,4"
create button "Check"
set the style of button "Check" to "checkBox"
create field "List"
set the text of field "List" to "one"
set the listBehavior of field "List" to true
set the lockText of field "List" to true
create field "Table"
set the text of field "Table" to "one" & tab & "two"
set the lockText of field "Table" to true
set the tabStops of field "Table" to "40"
repeat with n = 1 to the number of controls
  set the rect of control n to 20,20,140,64
  set the textSize of control n to 12
end repeat
put the formattedHeight of field "Own" && the formattedHeight of field "Plain"
put ready
`);
  await waitForMessage(page, "ready");
  const edges = async (name) =>
    JSON.parse(
      await page.eval(`JSON.stringify((() => {
        const s = getComputedStyle(document.querySelector('[data-name="${name}"]'));
        return ["Left", "Top", "Right", "Bottom"].map((e) => Math.round(parseFloat(s["padding" + e]) + parseFloat(s["border" + e + "Width"])));
      })())`),
    );
  assert.deepEqual(await edges("Plain"), [8, 4, 8, 4]);
  assert.deepEqual(await edges("Bare"), [8, 4, 8, 4]);
  assert.deepEqual(await edges("Thick"), [12, 8, 12, 8]);
  assert.deepEqual(await edges("Own"), [20, 6, 6, 1]);
  assert.deepEqual((await edges("Go")).filter((_, i) => i % 2 === 0), [4, 4]);
  assert.deepEqual((await edges("Far")).filter((_, i) => i % 2 === 0), [30, 4]);
  // Where the words themselves start, from the rect's left and top.
  const starts = async (name, word) =>
    JSON.parse(
      await page.eval(`JSON.stringify((() => {
        const el = document.querySelector('[data-name="${name}"]');
        const walk = document.createTreeWalker(el, NodeFilter.SHOW_TEXT);
        while (walk.nextNode()) if (walk.currentNode.data.includes("${word}")) break;
        const range = document.createRange();
        range.selectNodeContents(walk.currentNode);
        return Math.round(range.getBoundingClientRect().left - el.getBoundingClientRect().left);
      })())`),
    );
  assert.equal(await starts("Check", "Check"), 21);
  assert.equal(await starts("List", "one"), 8);
  assert.equal(await starts("Table", "one"), 8);
  assert.equal(await starts("Table", "two"), 48);
  // Two lines of 16 would be 40; one of 16 is 24, and 16 + 6 + 1.
  assert.ok((await messages(page)).includes("23 24"), String(await messages(page)));
});

test("a shadow stays inside the rect, however small the control", { skip }, async () => {
  // PRT-21 (maintainer, 2026-12-20): a browser makes no box smaller than its
  // borders and padding, which pushed the shadow of a small one outside.
  const page = await pageWith(`put 0 into n
repeat for each item tKind in "field,button"
  repeat for each item tSize in "60 40,24 16,12 12,40 6,3 3"
    repeat for each item tLook in "4 2 true,20 8 true,20 50 false,-20 8 true,4 0 true"
      add 1 to n
      if tKind is "field" then create field ("P" & n)
      else create button ("P" & n)
      set the rect of control ("P" & n) to 20,20,(20 + word 1 of tSize),(20 + word 2 of tSize)
      set the shadow of control ("P" & n) to true
      set the shadowOffset of control ("P" & n) to word 1 of tLook
      set the borderWidth of control ("P" & n) to word 2 of tLook
      set the threeD of control ("P" & n) to word 3 of tLook
    end repeat
  end repeat
end repeat
put ready
`);
  await waitForMessage(page, "ready");
  const outside = JSON.parse(await page.eval(`(() => {
    const card = document.querySelector(".xt-top .xt-card").getBoundingClientRect();
    const sizes = ["60 40", "24 16", "12 12", "40 6", "3 3"].map((s) => s.split(" ").map(Number));
    const wrong = [];
    for (const el of document.querySelectorAll('.xt-top [data-name^="P"]')) {
      const n = Number(el.dataset.name.slice(1)) - 1;
      const [w, h] = sizes[Math.floor(n / 5) % 5];
      const r = el.getBoundingClientRect();
      const off = parseFloat(getComputedStyle(el).boxShadow.split(") ")[1]) || 0;
      const [l, t] = [r.left - card.left - 20, r.top - card.top - 20];
      const all = [l + Math.min(0, off), t + Math.min(0, off), l + r.width + Math.max(0, off), t + r.height + Math.max(0, off)];
      if (all[0] < -0.1 || all[1] < -0.1 || all[2] > w + 0.1 || all[3] > h + 0.1 || r.width < 1 || r.height < 1) wrong.push([el.dataset.name, el.tagName, w + "x" + h, off, ...all.map(Math.round)].join(" "));
    }
    return JSON.stringify(wrong);
  })()`));
  assert.deepEqual(outside, []);
});

test("a script's cursor is shown until its handler ends", { skip }, async () => {
  // CUR-1: over a field too, and without drawing the card again.
  const page = await pageWith(`create field "F"
set the rect of field "F" to 20,20,120,60
create button "Busy"
set the rect of button "Busy" to 20,80,120,110
set the script of button "Busy" to "on mouseUp" & return & "set the cursor to watch" & return & "wait 700 milliseconds with messages" & return & "set the cursor to 24" & return & "wait 700 milliseconds with messages" & return & "end mouseUp"
set the defaultCursor to plus
put ready
`);
  await waitForMessage(page, "ready");
  await page.click('[aria-label="Close Message Box"]');
  const over = (what) => `getComputedStyle(document.querySelector(".xt-top ${what}")).cursor`;
  assert.equal(await page.eval(over(".xt-card")), "cell");
  const before = await page.eval(over("textarea"));
  await page.eval(`void (document.querySelector(".xt-top .xt-card").dataset.kept = "yes")`);
  await page.click('.xt-top button[aria-label="Busy"], .xt-top button.xt-button');
  await page.waitFor(`${over("textarea")} === "wait"`, { what: "the watch over the field" });
  await page.waitFor(`${over("textarea")}.startsWith("url(")`, { what: "MetaCard's cursor 24" });
  await page.waitFor(`${over("textarea")} === ${JSON.stringify(before)}`, { what: "the field's own cursor again" });
  assert.equal(await page.eval(`document.querySelector(".xt-top .xt-card").dataset.kept`), "yes");
});

test("a long script that never waits shows its cursor, and the busy ball turns (CUR-6)", { skip }, async () => {
  const page = await pageWith(`create button "Long"
set the rect of button "Long" to 20,20,120,50
set the script of button "Long" to "on mouseUp" & return & "put the milliseconds into t" & return & "repeat until the milliseconds - t > 1500" & return & "set cursor to busy" & return & "end repeat" & return & "end mouseUp"
put ready
`);
  await waitForMessage(page, "ready");
  await page.click('[aria-label="Close Message Box"]');
  // Each cursor shown, noted as it is set on the page.
  await page.eval(`void (() => { const root = document.documentElement; window.seen = new Set(); new MutationObserver(() => { const now = root.style.getPropertyValue("--xt-cursor"); if (root.classList.contains("xt-cursor")) window.seen.add(now); }).observe(root, { attributes: true }); })()`);
  await page.click('.xt-top [data-name="Long"]');
  await page.waitFor(`window.seen.size > 3 && !document.documentElement.classList.contains("xt-cursor")`, { what: "several pictures of the ball, and then none" });
  assert.ok(await page.eval(`[...window.seen].every((css) => css.startsWith("url("))`));
});

test("an image's hot spot is set by clicking on it, large (CUR-8)", { skip }, async () => {
  const page = await pageWith(`create image "Pin"
set the rect of image "Pin" to 0,0,20,16
put empty into tAlpha
repeat 320
  put numToByte(255) after tAlpha
end repeat
set the alphaData of image "Pin" to tAlpha
set the loc of this stack to 260,300
xtEditHotSpot the long id of image "Pin"
set the topLeft of stack "Hot Spot" to 560,160
choose pointer tool
put ready
`);
  await waitForMessage(page, "ready");
  const shown = '.xt-mode-palette [data-name="Shown"]';
  await page.waitFor(`!!document.querySelector(${JSON.stringify(shown)})`, { what: "the picture, large" });
  await new Promise((r) => setTimeout(r, 300)); // where the script moved it
  const at = await page.eval(`(() => { const r = document.querySelector(${JSON.stringify(shown)}).getBoundingClientRect(); return [r.left, r.top, r.width, r.height]; })()`);
  assert.deepEqual(at.slice(2), [240, 192]);
  // The ninth pixel across and the fourth down, 12 wide each.
  await page.send("Input.dispatchMouseEvent", { type: "mouseMoved", x: at[0] + 8 * 12 + 5, y: at[1] + 3 * 12 + 5 });
  await page.mouse("mousePressed", at[0] + 8 * 12 + 5, at[1] + 3 * 12 + 5);
  await page.mouse("mouseReleased", at[0] + 8 * 12 + 5, at[1] + 3 * 12 + 5);
  // The marker is around that pixel.
  await page.waitFor(`(() => { const r = document.querySelector('.xt-mode-palette [data-name="Spot"]').getBoundingClientRect(); return Math.round(r.left) === ${at[0] + 96} && Math.round(r.top) === ${at[1] + 36}; })()`, { what: "the hot spot chosen" });
  await photograph(page, "hot-spot");
});

test("the Tour's Cursors card: a picture as the cursor, its point moved, and back to the usual (CUR-3)", { skip }, async () => {
  const page = await tourCard("Cursors");
  const cursor = `getComputedStyle(document.querySelector(".xt-top .xt-card")).cursor.replace(/url\\([^)]*\\)/, "url")`;
  await page.waitFor(`${cursor} === "url 15 15, auto"`, { what: "the target as the cursor" });
  await new Promise((r) => setTimeout(r, 300));
  await page.click('.xt-top [data-name="Pencil"]');
  await page.waitFor(`${cursor} === "url 0 30, auto"`, { what: "the pencil's point" });
  await page.click('.xt-top [data-name="Large"]');
  await page.waitFor(`/^url 1[56] 1[56], auto$/.test(${cursor})`, { what: "its middle, where the large picture was clicked" });
  await page.click('.xt-top [data-name="Normal"]');
  await page.waitFor(`!document.documentElement.classList.contains("xt-cursor")`, { what: "the usual cursor" });
  await photograph(page, "tour-cursors");
  // The background's own buttons still work here.
  await page.click('.xt-top [data-name="Next"]');
  await page.waitFor(`!document.querySelector('.xt-top [data-name="Large"]')`, { what: "the next card" });
});

test("a script that fails leaves no busy cursor, and a list's line can be selected", { skip }, async () => {
  // CUR-4 and SEL-23, as HyperCard's New Features stack does both.
  const page = await pageWith(`create field "L"
set the rect of field "L" to 20,20,120,90
put "a" & return & "b" & return & "c" into field "L"
set the lockText of field "L" to true
set the listBehavior of field "L" to true
set the autoHilite of field "L" to true
create button "Fails"
set the rect of button "Fails" to 20,100,120,130
set the script of button "Fails" to "on mouseUp" & return & "set the cursor to watch" & return & "select line 2 of field 1" & return & "noSuchCommand" & return & "end mouseUp"
put ready
`);
  await waitForMessage(page, "ready");
  await page.click('[aria-label="Close Message Box"]');
  await page.click('.xt-top button.xt-button');
  await page.waitFor(`[...document.querySelectorAll("#console .message")].some((m) => m.textContent.includes("noSuchCommand"))`, { what: "the script's error" });
  await new Promise((r) => setTimeout(r, 200));
  assert.notEqual(await page.eval(`getComputedStyle(document.querySelector(".xt-top .xt-card")).cursor`), "wait");
  const said = await page.eval(`[...document.querySelectorAll("#console .message")].map((m) => m.textContent).join("|")`);
  assert.ok(!said.includes("not iterable"), said);
});

test("blendLevels and inks mix with the card", { skip }, async () => {
  // PRT-19: over a yellow card, as pixels: half red, cyan multiplied, the
  // card turned to its opposite, and nothing.
  const page = await pageWith(`set the backColor of this card to "255,255,0"
repeat with i = 1 to 4
  create graphic ("G" & i)
  set the lineSize of graphic i to 0
  set the backColor of graphic i to item i of "red,cyan,black,black"
  set the rect of graphic i to i * 50,50,i * 50 + 40,90
end repeat
set the blendLevel of graphic 1 to 50
set the ink of graphic 2 to "blendMultiply"
set the ink of graphic 3 to "reverse"
set the ink of graphic 4 to "noop"
set the blendLevel of this stack to 20
put ready
`);
  await waitForMessage(page, "ready");
  await page.click('[aria-label="Close Message Box"]');
  assert.equal(await page.eval(`document.querySelector(".xt-top").style.opacity`), "0.8");
  // The window solid again, to see the card's own colors.
  await page.eval(`void (document.querySelector(".xt-top").style.opacity = "")`);
  const box = JSON.parse(await page.eval(`JSON.stringify(document.querySelector(".xt-top .xt-card").getBoundingClientRect())`));
  const shot = await page.send("Page.captureScreenshot", { format: "png", clip: { x: box.x, y: box.y, width: 260, height: 100, scale: 1 } });
  const seen = JSON.parse(await page.eval(`new Promise((done) => { const i = new Image(); i.onload = () => { const c = document.createElement("canvas"); [c.width, c.height] = [260, 100]; const x = c.getContext("2d"); x.drawImage(i, 0, 0, 260, 100); done(JSON.stringify([70, 120, 170, 220].map((a) => [...x.getImageData(a, 70, 1, 1).data].slice(0, 3)))); }; i.src = "data:image/png;base64,${shot.data}"; })`));
  const wanted = [[255, 128, 0], [0, 255, 0], [0, 0, 255], [255, 255, 0]];
  const near = seen.every((c, i) => c.every((v, k) => Math.abs(v - wanted[i][k]) <= 40));
  assert.ok(near, JSON.stringify(seen));
});

test("the graphic tool draws a curve where the mouse goes", { skip }, async () => {
  // TL-10
  const page = await pageWith(`
set the grid to false
set the style of the templateGraphic to "curve"
choose graphic tool
`);
  await page.waitFor(`!!document.querySelector(".xt-top .xt-creating")`, { what: "drawing mode" });
  const box = JSON.parse(await page.eval(`JSON.stringify(document.querySelector(".xt-top .xt-card").getBoundingClientRect())`));
  const at = (type, x, y, buttons) => page.send("Input.dispatchMouseEvent", { type, x: box.x + x, y: box.y + y, button: "left", buttons, clickCount: 1 });
  await at("mousePressed", 50, 100, 1);
  // A hump: up 60 in the middle, and back down.
  for (let i = 1; i <= 20; i++) await at("mouseMoved", 50 + i * 5, 100 - Math.round(60 * Math.sin((i * Math.PI) / 20)), 1);
  await page.waitFor(`document.querySelectorAll(".xt-new-part").length === 1`, { what: "the curve so far" });
  await at("mouseReleased", 150, 100, 0);
  await page.waitFor(`!!document.querySelector(".xt-top .xt-graphic[data-ref]") && !document.querySelector(".xt-new-part")`, { what: "the curve" });
  const [l, t, w, h] = JSON.parse(await page.eval(`(() => { const e = document.querySelector(".xt-top .xt-graphic[data-ref]"); return JSON.stringify([e.offsetLeft, e.offsetTop, e.offsetWidth, e.offsetHeight]); })()`));
  assert.ok(Math.abs(l - 50) <= 2 && Math.abs(t - 40) <= 3 && Math.abs(w - 101) <= 4 && Math.abs(h - 61) <= 5, `${[l, t, w, h]}`);
});

test("Command, Control, or Option alone goes from drawing to the pointer tool", { skip }, async () => {
  // TL-28.
  const page = await pageWith(`
choose button tool
`);
  const drawing = `!!document.querySelector(".xt-top .xt-creating")`;
  const cursor = () => page.eval(`getComputedStyle(document.querySelector(".xt-top .xt-card")).cursor`);
  const key = (type, name, modifiers = 0) => page.send("Input.dispatchKeyEvent", { type, key: name, code: name.length > 1 ? `${name}Left` : `Key${name.toUpperCase()}`, modifiers });
  await page.waitFor(drawing, { what: "drawing mode" });
  const box = JSON.parse(await page.eval(`JSON.stringify(document.querySelector(".xt-top .xt-card").getBoundingClientRect())`));
  const mouse = (type, x, y, buttons) => page.send("Input.dispatchMouseEvent", { type, x: box.x + x, y: box.y + y, button: "left", buttons, clickCount: 1 });
  assert.equal(await cursor(), "crosshair");
  // With another key, or while a control is dragged out, the tool stays.
  await key("rawKeyDown", "Alt", 1);
  assert.equal(await cursor(), "default");
  await key("rawKeyDown", "b", 1);
  assert.equal(await cursor(), "crosshair");
  await key("keyUp", "b", 1);
  await key("keyUp", "Alt");
  await mouse("mousePressed", 20, 20, 1);
  await mouse("mouseMoved", 100, 50, 1);
  await key("rawKeyDown", "Alt", 1);
  await key("keyUp", "Alt");
  await mouse("mouseReleased", 100, 50, 0);
  await page.waitFor(`document.querySelectorAll(".xt-top .xt-button[data-ref]").length === 1`, { what: "the button drawn" });
  assert.equal(await page.eval(drawing), true, "still the button tool");
  // Alone, each goes to the pointer tool, with the new button selected.
  const tap = async (on, name, bit) => {
    const send = (type, modifiers) => on.send("Input.dispatchKeyEvent", { type, key: name, code: `${name}Left`, modifiers });
    await send("rawKeyDown", bit);
    await send("keyUp", 0);
    await on.waitFor(`!${drawing} && !!document.querySelector(".xt-top .xt-editing")`, { what: `${name} to choose the pointer tool` });
    assert.equal(await on.eval(`document.documentElement.classList.contains("xt-to-pointer")`), false);
  };
  await tap(page, "Alt", 1);
  assert.equal(await page.eval(`!!document.querySelector(".xt-top .xt-selected")`), true, "the new button selected");
  for (const [name, bit] of [["Control", 2], ["Meta", 4]]) {
    const other = await pageWith("choose field tool");
    await other.waitFor(drawing, { what: "drawing mode" });
    await tap(other, name, bit);
  }
});

test("Delete removes a shape just drawn, even after typing in the Message Box", { skip }, async () => {
  // TL-9: it is selected, and the tool stays.
  const page = await pageWith(`
choose graphic tool
put "ready"
`);
  await waitForMessage(page, "ready");
  await page.eval(`document.querySelector("textarea, input")?.focus()`);
  const typing = `!!document.activeElement.closest("textarea, input")`;
  assert.equal(await page.eval(typing), true, "typing in the Message Box first");
  const box = JSON.parse(await page.eval(`JSON.stringify([...document.querySelectorAll(".xt-creating")][0].getBoundingClientRect())`));
  const at = (type, x, y, buttons) => page.send("Input.dispatchMouseEvent", { type, x: box.x + x, y: box.y + y, button: "left", buttons, clickCount: 1 });
  await at("mousePressed", 20, 20, 1);
  await at("mouseMoved", 80, 60, 1);
  await at("mouseReleased", 80, 60, 0);
  await page.waitFor(`document.querySelectorAll(".xt-creating .xt-graphic[data-ref]").length === 1 && !!document.querySelector(".xt-creating .xt-selected")`, { what: "the shape, selected" });
  await page.key("Delete");
  await page.waitFor(`!document.querySelector(".xt-creating .xt-graphic") && !document.querySelector(".xt-creating .xt-selected")`, { what: "the shape gone" });
  assert.equal(await page.eval(`!!document.querySelector(".xt-creating")`), true, "still the graphic tool");
});

test("a new shape is drawn under the mouse, without a flicker", { skip }, async () => {
  // TL-8: on every frame from the first that shows it until after the
  // release there is one shape, never none and never two, and the picture
  // already on the card stays drawn.
  const page = await pageWith(`
set the grid to false
create image "Pic"
set the rect of image "Pic" to 300,20,340,60
repeat 1600 times
  put numToByte(0) & numToByte(255) & numToByte(0) & numToByte(0) after tRed
end repeat
set the imageData of image "Pic" to tRed
set the style of the templateGraphic to "oval"
set the lineSize of the templateGraphic to 4
choose graphic tool
`);
  await page.waitFor(`!!document.querySelector(".xt-top .xt-creating")`, { what: "drawing mode" });
  await page.eval(`(() => {
    window.frames_ = [];
    const look = () => {
      const shapes = [...document.querySelectorAll(".xt-top .xt-card .xt-graphic")];
      const pic = document.querySelector('.xt-top [data-name="Pic"]');
      window.frames_.push([shapes.length, shapes[0]?.style.width ?? "", shapes[0]?.style.borderRadius ?? "", !!pic?.complete && pic.naturalWidth > 0]);
      window.looking_ = requestAnimationFrame(look);
    };
    look();
  })()`);
  const box = JSON.parse(await page.eval(`JSON.stringify(document.querySelector(".xt-top .xt-card").getBoundingClientRect())`));
  const at = (type, x, y, buttons) => page.send("Input.dispatchMouseEvent", { type, x: box.x + x, y: box.y + y, button: "left", buttons, clickCount: 1 });
  const frame = () => page.eval(`new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(() => r(0))))`);
  await at("mousePressed", 20, 30, 1);
  for (let i = 1; i <= 10; i++) {
    await at("mouseMoved", 20 + 10 * i, 30 + 6 * i, 1);
    await frame();
  }
  assert.equal(await page.eval(`document.querySelectorAll(".xt-top .xt-new-part").length`), 1, "shown while the mouse is down");
  await at("mouseReleased", 120, 90, 0);
  await page.waitFor(`!!document.querySelector(".xt-top .xt-graphic[data-ref]") && !document.querySelector(".xt-new-part")`, { what: "the shape kept" });
  await frame();
  const seen = JSON.parse(await page.eval(`(cancelAnimationFrame(window.looking_), JSON.stringify(window.frames_))`));
  const drawn = seen.slice(seen.findIndex(([n]) => n > 0));
  assert.ok(drawn.length >= 10, `${drawn.length} frames`);
  assert.deepEqual([...new Set(drawn.map(([n]) => n))], [1], "always one shape");
  assert.deepEqual([...new Set(drawn.map((f) => f[2]))], ["50%"], "always an oval");
  assert.ok(seen.every((f) => f[3]), "the picture stays");
  const widths = [...new Set(drawn.map((f) => parseFloat(f[1])))];
  assert.ok(widths.length >= 8, `it follows the mouse: ${widths}`);
  assert.equal(widths.at(-1), 101);
  // No mark of it is left when the drag is called off.
  assert.equal(await page.eval(`document.querySelectorAll(".xt-edit-box").length`), 0);
});

test("the pencil paints in an image, mirrored", { skip }, async () => {
  // PNT-8, PNT-6: a stroke paints in the image under it, and with 2
  // mirrors again across the middle. The card reports the two pixels
  // every fifth of a second.
  const page = await pageWith(`
set the width of this stack to 200
set the height of this stack to 100
create image "I"
set the rect of image "I" to 0,0,200,100
set the brushMirrors of image "I" to 2
set the script of this card to "on report" & return & ¬
  "put byteToNum(byte 20 * 200 + 31 of the alphaData of image 1) && byteToNum(byte 79 * 200 + 31 of the alphaData of image 1)" & return & ¬
  "send report to me in 200 milliseconds" & return & "end report"
choose pencil tool
send report to this card in 200 milliseconds
`);
  await page.waitFor(`!!document.querySelector(".xt-top .xt-creating")`, { what: "painting mode" });
  await waitForMessage(page, "0 0");
  const box = JSON.parse(await page.eval(`JSON.stringify(document.querySelector(".xt-top .xt-card").getBoundingClientRect())`));
  const [x1, y1, x2, y2] = [10, 20, 50, 20];
  await page.send("Input.dispatchMouseEvent", { type: "mousePressed", x: box.x + x1, y: box.y + y1, button: "left", clickCount: 1 });
  for (let i = 1; i <= 4; i++) await page.send("Input.dispatchMouseEvent", { type: "mouseMoved", x: box.x + x1 + ((x2 - x1) * i) / 4, y: box.y + y1, button: "left", buttons: 1 });
  await page.send("Input.dispatchMouseEvent", { type: "mouseReleased", x: box.x + x2, y: box.y + y2, button: "left", clickCount: 1 });
  await waitForMessage(page, "255 255");
  assert.equal(await page.eval(`document.querySelectorAll(".xt-top .xt-card img").length`), 1);
});

test("an oval shows as it is dragged, before the release keeps it", { skip }, async () => {
  // PNT-15: while the mouse is down, a canvas in the image's place shows
  // the oval so far, larger then smaller; the picture is kept on release.
  const page = await pageWith(`
set the width of this stack to 200
set the height of this stack to 100
create image "I"
set the rect of image "I" to 0,0,200,100
set the filled to false
choose oval tool
`);
  await page.waitFor(`!!document.querySelector(".xt-top .xt-creating")`, { what: "painting mode" });
  const box = JSON.parse(await page.eval(`JSON.stringify(document.querySelector(".xt-top .xt-card").getBoundingClientRect())`));
  const at = (x, y, type, buttons = 1) =>
    page.send("Input.dispatchMouseEvent", { type, x: box.x + x, y: box.y + y, button: "left", buttons, clickCount: 1 });
  // Opaque pixels on the live canvas.
  const inked = `(() => { const c = document.querySelector(".xt-top .xt-paint-live"); if (!c) return -1;
    const d = c.getContext("2d").getImageData(0, 0, c.width, c.height).data; let n = 0;
    for (let i = 3; i < d.length; i += 4) if (d[i]) n++; return n; })()`;
  await at(20, 20, "mousePressed");
  await at(120, 80, "mouseMoved");
  await page.waitFor(`${inked} > 0`, { what: "the oval on the live canvas" });
  const big = await page.eval(inked);
  assert.equal(await page.eval(`document.querySelector(".xt-top .xt-image").style.visibility`), "hidden");
  await at(50, 40, "mouseMoved");
  await page.waitFor(`${inked} > 0 && ${inked} < ${big}`, { what: "a smaller oval" });
  await at(50, 40, "mouseReleased", 0);
  await page.waitFor(`!document.querySelector(".xt-top .xt-paint-live")`, { what: "the live canvas gone" });
  assert.equal(await page.eval(`document.querySelectorAll(".xt-top .xt-card img").length`), 1);
  assert.equal(await page.eval(`document.querySelector(".xt-top .xt-image").style.visibility`), "");
});

test("the polygon tool goes from click to click", { skip }, async () => {
  // PNT-20: each click is a corner, and the next side follows the mouse. A
  // double click ends it, the first corner closes it, Escape drops it.
  const page = await pageWith(`
set the width of this stack to 200
set the height of this stack to 100
create image "I"
set the rect of image "I" to 0,0,200,100
set the filled to false
set the lineSize to 1
choose polygon tool
`);
  await page.waitFor(`!!document.querySelector(".xt-top .xt-creating")`, { what: "painting mode" });
  const live = `!!document.querySelector(".xt-top .xt-paint-live")`;
  // Which of these points are painted, in the kept picture or the live one.
  const painted = (selector, points) =>
    page.eval(`(async () => {
      const from = document.querySelector(".xt-top ${selector}");
      if (from?.tagName === "IMG") await from.decode();
      const c = document.createElement("canvas");
      [c.width, c.height] = [200, 100];
      const g = c.getContext("2d");
      if (from) g.drawImage(from, 0, 0);
      return ${JSON.stringify(points)}.map(([x, y]) => (g.getImageData(x, y, 1, 1).data[3] ? "#" : ".")).join("");
    })()`);
  const at = async (type, [x, y], buttons = 0) => {
    const box = JSON.parse(await page.eval(`JSON.stringify(document.querySelector(".xt-top .xt-card").getBoundingClientRect())`));
    await page.send("Input.dispatchMouseEvent", { type, x: box.x + x, y: box.y + y, button: type === "mouseMoved" ? "none" : "left", buttons, clickCount: 1 });
  };
  const click = async (p) => {
    await at("mouseMoved", p);
    await at("mousePressed", p, 1);
    await at("mouseReleased", p);
  };
  const gone = () => page.waitFor(`!(${live})`, { what: "the live picture gone" });
  // The middle of each side of a triangle, the last not drawn yet.
  const sides = [[60, 10], [110, 40], [60, 40]];
  await click([10, 10]);
  await click([110, 10]);
  await at("mouseMoved", [110, 70]);
  await page.waitFor(live, { what: "the live picture" });
  const followed = async () => (await painted(".xt-paint-live", sides)) === "##.";
  for (let i = 0; i < 50 && !(await followed()); i++) await page.eval(`new Promise((r) => requestAnimationFrame(() => r(0)))`);
  assert.equal(await painted(".xt-paint-live", sides), "##.", "the side follows the mouse");
  await page.key("Escape");
  await gone();
  assert.equal(await painted("img.xt-image", sides), "...", "Escape keeps nothing");
  for (const p of [[10, 10], [110, 10], [110, 70], [110, 70]]) await click(p);
  await gone();
  assert.equal(await painted("img.xt-image", sides), "##.", "a double click leaves it open");
  for (const p of [[10, 10], [110, 10], [110, 70], [11, 11]]) await click(p);
  await gone();
  assert.equal(await painted("img.xt-image", sides), "###", "the first corner closes it");
});

test("the select tool chooses pixels, moves them, and clears them", { skip }, async () => {
  // PNT-21: with the mouse and the Delete key.
  const page = await pageWith(`
set the width of this stack to 200
set the height of this stack to 100
create image "I"
set the rect of image "I" to 0,0,200,100
set the filled to true
choose rectangle tool
drag from 20,20 to 39,39
choose select tool
`);
  await page.waitFor(`!!document.querySelector(".xt-top .xt-creating")`, { what: "painting mode" });
  const at = async (type, [x, y], buttons) => {
    const box = JSON.parse(await page.eval(`JSON.stringify(document.querySelector(".xt-top .xt-card").getBoundingClientRect())`));
    await page.send("Input.dispatchMouseEvent", { type, x: box.x + x, y: box.y + y, button: "left", buttons, clickCount: 1 });
  };
  // Are these points painted in the kept picture?
  const painted = (points) =>
    page.eval(`(async () => {
      const img = document.querySelector(".xt-top img.xt-image");
      await img.decode();
      const c = document.createElement("canvas");
      [c.width, c.height] = [200, 100];
      const g = c.getContext("2d");
      g.drawImage(img, 0, 0);
      return ${JSON.stringify(points)}.map(([x, y]) => (g.getImageData(x, y, 1, 1).data[3] ? "#" : ".")).join("");
    })()`);
  const ants = (left) => `document.querySelector(".xt-top .xt-paint-selection")?.style.left === "${left}px"`;
  const spots = [[25, 30], [35, 30], [125, 30]];
  assert.equal(await painted(spots), "##.");
  // Typing in the Message Box ends with the press, so Delete comes here.
  await page.eval(`document.querySelector("textarea, input")?.focus()`);
  // The left half of the square, then 100 to the right.
  await at("mousePressed", [10, 10], 1);
  await at("mouseMoved", [30, 50], 1);
  await at("mouseReleased", [30, 50], 0);
  await page.waitFor(ants(10), { what: "the box around what is chosen" });
  await at("mousePressed", [15, 15], 1);
  await at("mouseMoved", [115, 15], 1);
  await page.waitFor(`!!document.querySelector(".xt-top .xt-paint-live")`, { what: "the live picture" });
  await at("mouseReleased", [115, 15], 0);
  await page.waitFor(ants(110), { what: "the box moved" });
  assert.equal(await painted(spots), ".##");
  await page.key("Delete");
  await page.waitFor(`!document.querySelector(".xt-top .xt-paint-selection")`, { what: "nothing chosen" });
  assert.equal(await painted(spots), ".#.");
});

test("the lasso tool chooses what it is drawn around", { skip }, async () => {
  // PNT-22: a triangle of a filled square is moved off it. The square is
  // black, as white would be blank space the lasso lets go (PNT-28).
  const page = await pageWith(`
set the width of this stack to 200
set the height of this stack to 100
create image "I"
set the rect of image "I" to 0,0,200,100
set the filled to true
set the brushColor to "0,0,0"
choose rectangle tool
drag from 20,20 to 79,79
choose lasso tool
`);
  await page.waitFor(`!!document.querySelector(".xt-top .xt-creating")`, { what: "painting mode" });
  const box = JSON.parse(await page.eval(`JSON.stringify(document.querySelector(".xt-top .xt-card").getBoundingClientRect())`));
  const drag = async (points) => {
    for (const [i, [x, y]] of points.entries()) {
      await page.send("Input.dispatchMouseEvent", { type: i ? "mouseMoved" : "mousePressed", x: box.x + x, y: box.y + y, button: "left", buttons: 1, clickCount: 1 });
    }
    const [x, y] = points.at(-1);
    await page.send("Input.dispatchMouseEvent", { type: "mouseReleased", x: box.x + x, y: box.y + y, button: "left", buttons: 0, clickCount: 1 });
  };
  await drag([[25, 25], [75, 25], [25, 75]]);
  // PNT-28: the box hugs the triangle's pixels (those whose centers are
  // inside it), and the ants follow its own edge, an SVG path as wide and
  // tall as the box, not a rectangle.
  await page.waitFor(`document.querySelector(".xt-top .xt-paint-selection")?.style.width === "49px"`, { what: "the box around what is chosen" });
  const outline = JSON.parse(await page.eval(`(() => {
    const p = document.querySelector(".xt-top .xt-paint-selection.xt-lasso-selection path.xt-lasso-ants");
    if (!p) return "null";
    const b = p.getBBox();
    return JSON.stringify({ d: p.getAttribute("d"), w: b.width, h: b.height });
  })()`));
  assert.ok(outline, "the lasso's outline is drawn");
  assert.notEqual(outline.d, "M0 0L49 0L49 49L0 49Z", "the outline isn't the box");
  assert.ok(outline.d.split("L").length > 8, "a staircase down the triangle's long side");
  assert.equal(outline.w, 49);
  assert.equal(outline.h, 49);
  await drag([[35, 35], [80, 35], [135, 35]]);
  await page.waitFor(`document.querySelector(".xt-top .xt-paint-selection")?.style.left === "125px"`, { what: "the box moved" });
  const painted = await page.eval(`(async () => {
    const img = document.querySelector(".xt-top img.xt-image");
    await img.decode();
    const c = document.createElement("canvas");
    [c.width, c.height] = [200, 100];
    const g = c.getContext("2d");
    g.drawImage(img, 0, 0);
    return [[30, 30], [70, 70], [130, 30], [170, 70]].map(([x, y]) => (g.getImageData(x, y, 1, 1).data[3] ? "#" : ".")).join("");
  })()`);
  // Gone from inside the triangle, kept outside it, and only that moved.
  assert.equal(painted, ".##.");
});

test("the Tour's Painting card: its brush icon chooses the brush, and its lasso shows the shape's outline", { skip }, async () => {
  // TL-14's icons on the card; the lasso is chosen for real, and its
  // marching ants follow the shape it hugs (PNT-28), not a box.
  const file = join(dir, "tour-lasso.html");
  writeFileSync(file, pageHtml);
  const page = await browser.open(pathToFileURL(file).href);
  await page.waitFor(`document.querySelector(".xt-top .xt-title")?.textContent === "Tour"`, { what: "the Tour to open", timeout: 10000 });
  await page.click(`.xt-top [data-link="Painting"]`);
  await page.waitFor(`!!document.querySelector('.xt-top [data-name="Lasso"]')`, { what: "the Painting card" });
  await new Promise((r) => setTimeout(r, 800));
  const center = async (name) => {
    const r = JSON.parse(await page.eval(`JSON.stringify(document.querySelector('.xt-top [data-name="${name}"]').getBoundingClientRect())`));
    return [r.x + r.width / 2, r.y + r.height / 2];
  };
  const click = async ([x, y]) => {
    await page.send("Input.dispatchMouseEvent", { type: "mousePressed", x, y, button: "left", buttons: 1, clickCount: 1 });
    await page.send("Input.dispatchMouseEvent", { type: "mouseReleased", x, y, button: "left", buttons: 0, clickCount: 1 });
  };
  const mark = `document.querySelector('.xt-top [data-name="Tool Mark"]').getBoundingClientRect()`;
  await click(await center("Spray"));
  const spray = await center("Spray");
  await page.waitFor(`Math.abs(${mark}.x + ${mark}.width / 2 - ${spray[0]}) < 2`, { what: "the spray marked" });
  await click(await center("Brush"));
  const brush = await center("Brush");
  await page.waitFor(`Math.abs(${mark}.x + ${mark}.width / 2 - ${brush[0]}) < 2`, { what: "the brush marked" });
  // The card stays in the browse tool for the brush; the lasso is chosen.
  assert.equal(await page.eval(`!!document.querySelector(".xt-top .xt-creating")`), false);
  await click(await center("Lasso"));
  await page.waitFor(`!!document.querySelector(".xt-top .xt-creating")`, { what: "the lasso chosen" });
  // A loop round the card's green triangle.
  const canvas = JSON.parse(await page.eval(`JSON.stringify(document.querySelector('.xt-top [data-name="Canvas"]').getBoundingClientRect())`));
  const loop = [[120, 92], [225, 92], [225, 180], [120, 180]].map(([x, y]) => [canvas.x + x, canvas.y + y]);
  for (const [i, [x, y]] of loop.entries()) {
    await page.send("Input.dispatchMouseEvent", { type: i ? "mouseMoved" : "mousePressed", x, y, button: "left", buttons: 1, clickCount: 1 });
  }
  await page.send("Input.dispatchMouseEvent", { type: "mouseReleased", x: loop[0][0], y: loop[0][1], button: "left", buttons: 0, clickCount: 1 });
  await page.waitFor(`!!document.querySelector(".xt-top .xt-paint-selection")`, { what: "something lassoed" });
  const shown = await page.eval(`(() => {
    const s = document.querySelector(".xt-top .xt-paint-selection");
    return [s.classList.contains("xt-lasso-selection"), s.querySelector("path.xt-lasso-ants")?.getAttribute("d") ?? "", s.style.width].join("|");
  })()`);
  const [isLasso, d, width] = shown.split("|");
  assert.equal(isLasso, "true", "the ants are the lasso's");
  assert.match(d, /^M[\d. L]+Z$/, "an SVG path");
  // Not a rectangle: a staircase down the triangle's sides, in a box
  // hugged to the triangle, well inside the loop drawn.
  assert.ok(d.split("L").length > 8, `the triangle's outline: ${d}`);
  assert.ok(parseInt(width) < 95, `the box hugs the triangle: ${width}`);
  // Escape puts the lasso down, and the card's buttons work again.
  await page.key("Escape");
  await page.waitFor(`!document.querySelector(".xt-top .xt-creating")`, { what: "the browse tool again" });
});

test("a click in a see-through group's empty space reaches what is beneath", { skip }, async () => {
  // GRP-3: the group is above the button, but only its parts take clicks,
  // as in OpenXTalk (OXT-Beyond 9.7.1, click at, 2026-12-11).
  const page = await pageWith(`
create button "Under"
set the rect of button "Under" to 20,100,80,120
set the script of button "Under" to "on mouseUp" & return & "put the short name of me" & return & "end mouseUp"
create group "G"
create button "A" in group "G"
set the rect of button "A" to 20,20,80,40
create button "B" in group "G"
set the rect of button "B" to 20,200,80,220
`);
  await page.waitFor(`!!document.querySelector('.xt-top [data-name="Under"]')`, { what: "the button" });
  const r = JSON.parse(await page.eval(`JSON.stringify(document.querySelector('.xt-top [data-name="Under"]').getBoundingClientRect())`));
  const [x, y] = [r.x + r.width / 2, r.y + r.height / 2];
  assert.equal(await page.eval(`document.elementFromPoint(${x}, ${y})?.dataset.name`), "Under");
  await page.send("Input.dispatchMouseEvent", { type: "mousePressed", x, y, button: "left", clickCount: 1 });
  await page.send("Input.dispatchMouseEvent", { type: "mouseReleased", x, y, button: "left", clickCount: 1 });
  await waitForMessage(page, "Under");
});

test("a field without a border is see-through, its text where it was", { skip }, async () => {
  // FDR-1: showBorder false takes the border away and not the margins, as in
  // OXT (MRG-2); opaque false shows what is behind the field.
  const page = await pageWith(`
create field "L"
set the rect of field "L" to "20,20,60,32"
set the showBorder of field "L" to false
set the opaque of field "L" to false
create field "F"
set the rect of field "F" to "20,60,120,90"
`);
  await page.waitFor(`document.querySelectorAll(".xt-top .xt-field").length === 2`, { what: "two fields" });
  const look = await page.eval(`JSON.stringify([...document.querySelectorAll(".xt-top .xt-field")].map((f) => {
    const s = getComputedStyle(f);
    return [s.borderTopStyle, s.paddingTop, s.backgroundColor];
  }))`);
  const [l, f] = JSON.parse(look);
  assert.deepEqual(l, ["none", "4px", "rgba(0, 0, 0, 0)"], "no border, see-through");
  assert.equal(f[0], "solid", "a field shows its border by default");
});

test("arrows in a field send arrowKey; the caret moves unless a handler takes it", { skip }, async () => {
  // KEY-5: a field's arrowKey; passed, the caret moves as usual; taken, it
  // stays where it was.
  const page = await pageWith(`
create field "F"
set the rect of field "F" to "20,20,260,50"
put "abcdef" into field "F"
set the script of field "F" to "on arrowKey k; put k; if k is not left then pass arrowKey; end arrowKey"
`);
  await page.eval(`(() => { const f = document.querySelector(".xt-top .xt-field"); f.focus(); f.setSelectionRange(2, 2); })()`);
  // With its key code, or Chrome doesn't move the caret for it.
  const arrow = async (key, code) => {
    for (const type of ["keyDown", "keyUp"]) {
      await page.send("Input.dispatchKeyEvent", { type, key, code: key, windowsVirtualKeyCode: code });
    }
  };
  await arrow("ArrowRight", 39);
  await waitForMessage(page, "right");
  await page.waitFor(`document.querySelector(".xt-top .xt-field").selectionStart === 3`, { what: "the caret moved" });
  await arrow("ArrowLeft", 37);
  await waitForMessage(page, "left");
  await page.waitFor(`document.querySelector(".xt-top .xt-field").selectionStart === 3`, { what: "the caret stayed" });
});

test("keys send rawKeyDown, escapeKey, functionKey, enterKey, keyUp, and enterInField (FN-4)", { skip }, async () => {
  // KEY-6 to KEY-9: X11 key codes (Escape 65307, F5 65474), as LiveCode and
  // OpenXTalk use; a field's keypad Enter sends enterInField. Each handler
  // puts a number of its own: 27 escape, 100 + n function key, 3 Enter.
  const page = await pageWith(`
create field "F"
set the rect of field "F" to "20,20,260,50"
set the script of field "F" to "on enterInField; put 13; end enterInField"
set the script of this card to "on rawKeyDown k; put k; pass rawKeyDown; end rawKeyDown" & return & "on escapeKey; put 27; end escapeKey" & return & "on functionKey n; put 100 + n; end functionKey" & return & "on enterKey; put 3; end enterKey" & return & "on keyUp k; put k; end keyUp"
`);
  const press = async (key, code, vk, text) => {
    await page.send("Input.dispatchKeyEvent", { type: "keyDown", key, code, windowsVirtualKeyCode: vk, ...(text ? { text } : {}) });
    await page.send("Input.dispatchKeyEvent", { type: "keyUp", key, code, windowsVirtualKeyCode: vk });
  };
  await page.eval(`document.activeElement?.blur()`);
  await press("Escape", "Escape", 27);
  await waitForMessage(page, "65307");
  await waitForMessage(page, "27");
  await press("F5", "F5", 116);
  await waitForMessage(page, "105");
  await press("Enter", "NumpadEnter", 13, "\r");
  await waitForMessage(page, "3");
  await press("q", "KeyQ", 81, "q");
  await waitForMessage(page, "q");
  await page.eval(`document.querySelector(".xt-top .xt-field").focus()`);
  await press("Enter", "NumpadEnter", 13, "\r");
  await waitForMessage(page, "13");
});

test("idle reaches a card that handles it, every idleRate (FN-3)", { skip }, async () => {
  // IDL-1, IDL-2: sent while nothing runs; the handler stops it after 3.
  const page = await pageWith(`
set the idleRate to 50
set the script of this card to "on idle; global gIdles; add 1 to gIdles; put gIdles; if gIdles is 3 then set the script of me to empty; end idle"
`);
  await waitForMessage(page, "3");
});

test("find selects the match in the page, and the page reports a selection", { skip }, async () => {
  const page = await pageWith(`
create field "F"
set the rect of field "F" to "20,20,260,60"
put "héllo world" into field "F"
create button "Which"
set the rect of button "Which" to "20,80,140,108"
set the script of button "Which" to "on mouseUp; put the selectedText; end mouseUp"
find "world"
`);
  await page.waitFor(`(() => { const f = document.querySelector(".xt-field"); return f && f.value.slice(f.selectionStart, f.selectionEnd) === "world"; })()`, {
    what: "world selected",
  });
  // The person selects "héllo" (5 characters); the engine is told.
  await page.eval(`(() => { const f = document.querySelector(".xt-field"); f.focus(); f.setSelectionRange(0, 5); f.dispatchEvent(new Event("select")); })()`);
  await page.click({ selector: ".xt-button", text: "Which" });
  await waitForMessage(page, "héllo");
});

test("blinds, checkerboard, and the page curl are drawn", { skip }, async () => {
  // VFX-8, VFX-9: the names quoted, as in real stacks.
  for (const name of ["venetian blinds", "checkerboard", "curl", "curl right", "iris close to black"]) {
    const page = await pageWith(`
create button "Next"
set the rect of button "Next" to "20,20,140,48"
set the script of button "Next" to "on mouseUp; visual effect" && quote & "${name}" & quote && "very slow; go next; end mouseUp"
create card "Two"
go first card
`);
    await page.click(".xt-button");
    await page.waitFor(`document.getAnimations().some((a) => a.effect.getKeyframes().some((k) => /polygon|circle/.test(k.clipPath)))`, { what: name });
    // Afterwards only the new card is left.
    await page.waitFor(`document.querySelectorAll(".xt-window .xt-card").length === 1`, { what: "the effect to end", timeout: 6000 });
    assert.equal(await page.eval(`document.querySelectorAll(".xt-curl").length`), 0);
  }
});

test("a combo box is typed in, filters its list, and looks unlike an option menu", { skip }, async () => {
  // MNU-43.
  const page = await pageWith(`
create button "Opt"
set the style of button "Opt" to "menu"
set the menuMode of button "Opt" to "option"
set the text of button "Opt" to "Apple" & return & "Banana" & return & "Cherry"
set the rect of button "Opt" to "20,20,160,44"
create button "Combo"
set the style of button "Combo" to "menu"
set the menuMode of button "Combo" to "comboBox"
set the text of button "Combo" to "Apple" & return & "Banana" & return & "Cherry"
set the rect of button "Combo" to "20,60,160,84"
set the script of button "Combo" to "on menuPick p; put p into field 1; end menuPick; on openField; put opened into field 2; end openField; on closeField; put closed into field 2; end closeField"
create field "Picked"
set the rect of field "Picked" to "20,100,160,124"
create field "State"
set the rect of field "State" to "20,130,160,154"
`);
  const combo = `document.querySelector('[data-name="Combo"]')`;
  const items = `[...document.querySelectorAll(".xt-menu .xt-menu-label")].map((e) => e.textContent).join()`;
  const field = (name) => `document.querySelector('[data-name="${name}"]').value`;
  assert.equal(await page.eval(`!!document.querySelector('[data-name="Opt"] input')`), false);
  assert.equal(await page.eval(`${combo}.querySelector("input").value`), "");
  // Clicking the text puts the caret there and opens no list.
  await page.click('[data-name="Combo"] .xt-combo-text');
  await page.waitFor(`${field("State")} === "opened"`, { what: "openField" });
  assert.equal(await page.eval(`document.querySelectorAll(".xt-menu").length`), 0);
  // Typing shows the items with it, and keeps the focus in the text.
  await page.press("an");
  await page.waitFor(`${items} === "Banana"`, { what: "the list, filtered" });
  assert.equal(await page.eval(`document.activeElement.className + ${combo}.querySelector("input").value`), "xt-combo-textan");
  if (process.env.XT_SHOT) {
    const { data } = await page.send("Page.captureScreenshot", { format: "png" });
    writeFileSync(`${process.env.XT_SHOT}-combo.png`, Buffer.from(data, "base64"));
  }
  // Down goes into the list, and Return chooses there.
  await page.key("ArrowDown");
  await page.waitFor(`document.activeElement.classList.contains("xt-menu-item")`, { what: "an item with the focus" });
  await page.press("\n");
  await page.waitFor(`${field("Picked")} === "Banana"`, { what: "menuPick" });
  assert.equal(await page.eval(`${combo}.querySelector("input").value`), "Banana");
  // The arrow shows them all, and closes the list again.
  await page.click('[data-name="Combo"] .xt-combo-arrow');
  await page.waitFor(`${items} === "Apple,Banana,Cherry"`, { what: "the whole list" });
  await page.click('[data-name="Combo"] .xt-combo-arrow');
  await page.waitFor(`!document.querySelector(".xt-menu")`, { what: "the list to close" });
  // Return chooses the item typed in full; other text just stays.
  await page.eval(`${combo}.querySelector("input").select()`);
  await page.press("cherry\n");
  await page.waitFor(`${field("Picked")} === "Cherry"`, { what: "the typed item chosen" });
  await page.eval(`${combo}.querySelector("input").select()`);
  // MNU-46: the best match is highlighted, and Return chooses it; one that
  // starts with the text comes before one that only contains it.
  const match = `document.querySelector(".xt-menu-match .xt-menu-label")?.textContent`;
  await page.press("a");
  await page.waitFor(`${match} === "Apple"`, { what: "the best match" });
  await page.press("n\n");
  await page.waitFor(`${field("Picked")} === "Banana"`, { what: "the match chosen" });
  await page.waitFor(`${combo}.querySelector("input").value === "Banana"`, { what: "its label" });
  // After Escape, Return leaves what was typed.
  await page.eval(`${combo}.querySelector("input").select()`);
  await page.press("ch");
  await page.waitFor(`${match} === "Cherry"`, { what: "another match" });
  await page.key("Escape");
  await page.waitFor(`!document.querySelector(".xt-menu")`, { what: "Escape to close the list" });
  await page.press("\n");
  await new Promise((r) => setTimeout(r, 200));
  assert.equal(await page.eval(`${combo}.querySelector("input").value + ${field("Picked")}`), "chBanana");
  await page.eval(`${combo}.querySelector("input").select()`);
  await page.press("fig");
  await page.click('[data-name="State"]');
  await page.waitFor(`${field("State")} === "closed"`, { what: "closeField" });
  assert.equal(await page.eval(`${combo}.querySelector("input").value + ${field("Picked")}`), "figBanana");
});

test("a click from a field just typed in to another puts the caret there", { skip }, async () => {
  // EVT-25: the press draws the typed text, and so replaces the other field.
  const page = await pageWith(`create field "A"
set the rect of field "A" to "20,20,160,44"
create field "B"
set the rect of field "B" to "20,50,160,74"
put "some words" into field "B"
create field "Log"
set the rect of field "Log" to "200,20,320,200"
set the script of field "A" to "on closeField; put closed & return after field \\"Log\\"; end closeField"
set the script of field "B" to "on openField; put opened & return after field \\"Log\\"; end openField"`.replaceAll('\\"Log\\"', "3"));
  const field = (name) => `document.querySelector('[data-name="${name}"]')`;
  await page.click('[data-name="A"]');
  await page.press("x");
  await page.click('[data-name="B"]');
  await page.waitFor(`document.activeElement === ${field("B")}`, { what: "the other field to have the focus" });
  await page.waitFor(`${field("Log")}.value.trim() === "closed\\nopened"`, { what: "closeField, then openField" });
  await page.press("y");
  await page.waitFor(`${field("B")}.value.length === 11`, { what: "typing there" });
});

test("a searchField has an icon, finds as it is typed in, and clears", { skip }, async () => {
  // SCH-1 to SCH-3.
  const page = await pageWith(`
create searchField "Find"
set the text of button "Find" to "Apple" & return & "Banana" & return & "Cherry"
set the rect of button "Find" to "20,20,200,46"
set the script of button "Find" to "on menuPick p; put p into field 1; end menuPick; on textChanged; put the label of me into field 2; end textChanged"
create field "Picked"
set the rect of field "Picked" to "20,100,160,124"
create field "Typed"
set the rect of field "Typed" to "20,130,160,154"
create searchField "Own"
set the iconPath of searchField "Own" to "M0,0 L10,5 L0,10 Z"
set the rect of searchField "Own" to "220,20,400,46"
create searchField "None"
set the iconPath of searchField "None" to empty
set the rect of searchField "None" to "220,60,400,86"
`);
  const find = `document.querySelector('[data-name="Find"]')`;
  const field = (name) => `document.querySelector('[data-name="${name}"]').value`;
  const icon = (name) => page.eval(`(() => { const i = document.querySelector('[data-name="${name}"] .xt-search-icon'); return i && i.getAttribute("viewBox") + "|" + i.querySelector("path").getAttribute("d"); })()`);
  assert.match(await icon("Find"), /^3 3 18 18\|M10,3 /);
  assert.equal(await icon("Own"), "0 0 10 10|M0,0 L10,5 L0,10 Z");
  assert.equal(await icon("None"), null);
  const clears = `${find}.querySelector(".xt-search-clear").checkVisibility()`;
  assert.equal(await page.eval(clears), false);
  // A click on the icon goes into the text, and typing filters the list.
  await page.click('[data-name="Find"] .xt-search-icon');
  await page.press("an");
  await page.waitFor(`document.querySelector(".xt-menu-match .xt-menu-label")?.textContent === "Banana"`, { what: "the match" });
  await page.waitFor(`${field("Typed")} === "an" && ${clears}`, { what: "textChanged and the clear button" });
  if (process.env.XT_SHOT) {
    const { data } = await page.send("Page.captureScreenshot", { format: "png" });
    writeFileSync(`${process.env.XT_SHOT}-search.png`, Buffer.from(data, "base64"));
  }
  await page.press("\n");
  await page.waitFor(`${field("Picked")} === "Banana"`, { what: "menuPick" });
  await page.click('[data-name="Find"] .xt-search-clear');
  await page.waitFor(`${field("Typed")} === "" && ${find}.querySelector("input").value === "" && !${clears}`, { what: "the text cleared" });
  assert.equal(await page.eval(`${find}.contains(document.activeElement)`), true);
});

test("a searchField is dark with light text in a dark stack, and the reverse", { skip }, async () => {
  // SCH-1: its ground and text follow the stackAppearance, as a field's do.
  const look = {};
  for (const mode of ["dark", "light"]) {
    const page = await pageWith(`
set the stackAppearance of this stack to "${mode}"
create searchField "Find"
set the label of searchField "Find" to "text"
set the rect of searchField "Find" to "20,20,200,46"
`);
    // Its text's color, and its ground's, each as how light it is, 0 to 255.
    look[mode] = JSON.parse(
      await page.eval(`JSON.stringify((() => {
        const input = document.querySelector('[data-name="Find"] input');
        const paint = document.createElement("canvas").getContext("2d", { willReadFrequently: true });
        const light = (color) => { paint.clearRect(0, 0, 1, 1); paint.fillStyle = color; paint.fillRect(0, 0, 1, 1); const [r, g, b] = paint.getImageData(0, 0, 1, 1).data; return (r + g + b) / 3; };
        return [getComputedStyle(input).color, getComputedStyle(input.parentElement).backgroundColor].map(light);
      })())`),
    );
    if (process.env.XT_SHOT) {
      const { data } = await page.send("Page.captureScreenshot", { format: "png" });
      writeFileSync(`${process.env.XT_SHOT}-search-${mode}.png`, Buffer.from(data, "base64"));
    }
  }
  assert.ok(look.dark[0] > 200 && look.dark[1] < 60, `dark: ${look.dark}`);
  assert.ok(look.light[0] < 60 && look.light[1] > 240, `light: ${look.light}`);
});

test("a combo box's autoComplete says what typing does", { skip }, async () => {
  // MNU-47.
  const make = (name, top, how) => `
create button "${name}"
set the style of button "${name}" to "menu"
set the menuMode of button "${name}" to "comboBox"
set the text of button "${name}" to "Apple" & return & "Banana" & return & "Nectarine"
set the rect of button "${name}" to "20,${top},160,${top + 24}"
set the autoComplete of button "${name}" to "${how}"
set the script of button "${name}" to "on closeField; put closed & return after field 1; end closeField; on exitField; put exited & return after field 1; end exitField; on menuPick p; put p & return after field 1; end menuPick"`;
  const page = await pageWith(`create field "Log"
set the rect of field "Log" to "200,20,320,200"
${make("Plain", 20, "")}
${make("Starts", 50, "filter,starts")}
${make("Complete", 80, "complete")}
${make("Mark", 110, "highlight")}
`);
  const input = (name) => `document.querySelector('[data-name="${name}"] input')`;
  const items = `[...document.querySelectorAll(".xt-menu .xt-menu-label")].map((e) => e.textContent).join()`;
  const log = `document.querySelector('[data-name="Log"]').value.trim().replaceAll("\\n", ",")`;
  const settle = () => new Promise((r) => setTimeout(r, 200));
  const typeIn = async (name, text) => {
    await page.click(`[data-name="${name}"] input`);
    await page.press(text);
    await settle();
  };
  // Nothing: no list.
  await typeIn("Plain", "na");
  assert.deepEqual(await page.eval(`[${input("Plain")}.value, ${items}]`), ["na", ""]);
  // Only items that start with it, none highlighted.
  await typeIn("Starts", "n");
  assert.deepEqual(await page.eval(`[${items}, !!document.querySelector(".xt-menu-match")]`), ["Nectarine", false]);
  // Its list lies over the next one.
  await page.key("Escape");
  // The rest is typed and selected, and the next key goes on from there.
  await typeIn("Complete", "ba");
  const completed = `(() => { const i = ${input("Complete")}; return [i.value, i.selectionStart, i.selectionEnd, ${items}]; })()`;
  assert.deepEqual(await page.eval(completed), ["banana", 2, 6, ""]);
  await page.press("n");
  await settle();
  assert.deepEqual(await page.eval(completed), ["banana", 3, 6, ""]);
  await page.press("d");
  await settle();
  assert.deepEqual((await page.eval(completed)).slice(0, 1), ["band"]);
  // The whole list, with the match marked. Going into the list and
  // choosing there doesn't leave the combo box; clicking elsewhere does.
  await page.eval(`${log}`);
  await typeIn("Mark", "na");
  assert.deepEqual(await page.eval(`[${items}, document.querySelector(".xt-menu-match .xt-menu-label").textContent]`), ["Apple,Banana,Nectarine", "Banana"]);
  assert.equal(await page.eval(log), "closed,closed,closed");
  await page.key("ArrowDown");
  await settle();
  assert.equal(await page.eval(log), "closed,closed,closed");
  await page.press("\n");
  await page.waitFor(`${log} === "closed,closed,closed,Nectarine"`, { what: "menuPick alone" });
  await page.waitFor(`document.activeElement === ${input("Mark")}`, { what: "the text to have the focus" });
  await page.click('[data-name="Log"]');
  await page.waitFor(`${log} === "closed,closed,closed,Nectarine,closed"`, { what: "closeField on leaving" });
});

test("an option menu has arrows up and down, and opens at the item it is set to", { skip }, async () => {
  // MNU-45.
  const page = await pageWith(`
create button "Opt"
set the style of button "Opt" to "menu"
set the menuMode of button "Opt" to "option"
repeat with i = 1 to 20
  put "Item" && i & return after tItems
end repeat
delete the last char of tItems
set the text of button "Opt" to tItems
set the rect of button "Opt" to "20,150,160,174"
create button "Pop"
set the style of button "Pop" to "menu"
set the menuMode of button "Pop" to "popup"
set the rect of button "Pop" to "20,190,160,214"
lock messages
set the menuHistory of button "Opt" to 3
unlock messages
`);
  const opt = `document.querySelector('[data-name="Opt"]')`;
  assert.equal(await page.eval(`${opt}.textContent`), "Item 3");
  assert.ok(await page.eval(`${opt}.querySelector(".xt-option-arrows").getBoundingClientRect().height > 6`));
  // MNU-48: its corners are rounded; the other menu buttons' aren't.
  assert.equal(await page.eval(`getComputedStyle(${opt}).borderRadius`), "6px");
  assert.equal(await page.eval(`getComputedStyle(document.querySelector('[data-name="Pop"]')).borderRadius`), "0px");
  if (process.env.XT_SHOT) {
    const { data } = await page.send("Page.captureScreenshot", { format: "png" });
    writeFileSync(`${process.env.XT_SHOT}-option-button.png`, Buffer.from(data, "base64"));
  }
  // The item with the focus is over the button, whichever is chosen.
  const over = `(() => {
    const mid = (el) => { const r = el.getBoundingClientRect(); return r.top + r.height / 2; };
    const item = document.activeElement;
    return item.classList.contains("xt-menu-item") ? [item.querySelector(".xt-menu-label").textContent, Math.abs(mid(item) - mid(${opt})) < 2] : null;
  })()`;
  await page.click('[data-name="Opt"]');
  await page.waitFor(over, { what: "the menu" });
  assert.deepEqual(await page.eval(over), ["Item 3", true]);
  if (process.env.XT_SHOT) {
    const { data } = await page.send("Page.captureScreenshot", { format: "png" });
    writeFileSync(`${process.env.XT_SHOT}-option.png`, Buffer.from(data, "base64"));
  }
  // The arrow keys go both ways from there.
  await page.key("ArrowUp");
  await page.press("\n");
  await page.waitFor(`${opt}.textContent === "Item 2"`, { what: "the item above" });
  await page.eval(`${opt}.click()`);
  await page.waitFor(over, { what: "the menu again" });
  assert.deepEqual(await page.eval(over), ["Item 2", true]);
  await page.key("Escape");
  // One in the middle of a list that scrolls (menuLines is 5).
  await page.eval(`${opt}.click()`);
  for (let i = 0; i < 10; i++) await page.key("ArrowDown");
  await page.press("\n");
  await page.waitFor(`${opt}.textContent === "Item 12"`, { what: "an item further down" });
  await page.eval(`${opt}.click()`);
  await page.waitFor(over, { what: "the menu once more" });
  assert.deepEqual(await page.eval(over), ["Item 12", true]);
});

test("moving cards stay inside the stack's window", { skip }, async () => {
  // VFX-12: push up brings the new card in from below the window. Without a
  // clip, a point just under the window would be on it.
  const page = await pageWith(`
set the rect of this stack to "40,60,340,220"
create button "Next"
set the rect of button "Next" to "20,20,140,48"
set the script of button "Next" to "on mouseUp; go next card with visual effect push up very slowly; end mouseUp"
create card "Two"
set the backColor of this card to "gold"
go first card
`);
  await page.click(".xt-button");
  await page.waitFor(`document.querySelectorAll(".xt-window .xt-card").length === 2`, { what: "the effect to start" });
  const seen = await page.eval(`(() => {
    const frame = document.querySelector(".xt-window.xt-top");
    const r = frame.getBoundingClientRect();
    const below = document.elementFromPoint(r.left + r.width / 2, r.bottom + 10);
    return { overflow: getComputedStyle(frame).overflow, onCard: !!below?.closest(".xt-card") };
  })()`);
  assert.deepEqual(seen, { overflow: "clip", onCard: false });
  await page.waitFor(`document.querySelectorAll(".xt-window .xt-card").length === 1`, { what: "the effect to end", timeout: 6000 });
  assert.equal(await page.eval(`getComputedStyle(document.querySelector(".xt-window.xt-top")).overflow`), "visible");
});

test("a visual effect animates the card change", { skip }, async () => {
  const page = await pageWith(`
set the backColor of this card to "navy"
create button "Next"
set the rect of button "Next" to "20,20,140,48"
set the script of button "Next" to "on mouseUp; go next card with visual effect dissolve very slowly; end mouseUp"
create card "Two"
set the backColor of this card to "gold"
go first card
`);
  await page.click(".xt-button");
  // While the effect runs, the old card's copy lies over the new one.
  await page.waitFor(`document.querySelectorAll(".xt-window .xt-card").length === 2`, { what: "the old card over the new" });
  const animating = await page.eval(`document.getAnimations().length > 0`);
  assert.ok(animating, "an animation runs");
  // Afterwards only the new card is left.
  await page.waitFor(`document.querySelectorAll(".xt-window .xt-card").length === 1`, { what: "the effect to end", timeout: 4000 });
  assert.equal(await page.eval(`document.querySelector(".xt-card").dataset.ref`), "card id 4 of stack id 1");
});

test("at Browsing the person can't type into fields, but scripts still can", { skip }, async () => {
  const page = await pageWith(`
create field "F"
set the rect of field "F" to "20,20,220,60"
put "from a script" into field "F"
set the userLevel to 1
put the userLevel
`);
  await waitForMessage(page, "1");
  assert.equal(await page.eval(`document.querySelector(".xt-field").readOnly`), true);
  await page.click(".xt-field");
  await page.key("x");
  assert.equal(await page.eval(`document.querySelector(".xt-field").value`), "from a script");
});

test("the Message Box's Script tab runs several lines when Run is clicked", { skip }, async () => {
  // MSG-4: real clicks on the palette's tab and Run button, so ones that
  // don't respond are caught. The lines run on the stack's card.
  const page = await pageWith(`set the script of this card to "function twice p; return p * 2; end twice"
put "loaded"`);
  await waitForMessage(page, "loaded");
  const box = `[...document.querySelectorAll(".xt-window")].find((w) => w.querySelector(".xt-title")?.textContent === "Message Box")`;
  const mark = (selector, t) => page.eval(`${box}.querySelector(${JSON.stringify(selector)}).dataset.t = ${JSON.stringify(t)}`);
  await mark('.xt-button[data-name="Script"]', "tab");
  await page.click('[data-t="tab"]');
  await page.waitFor(`!${box}.querySelector('.xt-field[data-name="Script"]').hidden`, { what: "the Script tab" });
  await mark('.xt-field[data-name="Script"]', "script");
  await page.click('[data-t="script"]');
  await page.type("put 1 + 1 into x\nput twice(x)");
  await mark('.xt-button[data-name="Run"]', "run");
  await page.click('[data-t="run"]');
  await waitForMessage(page, "4");
  await page.waitFor(`${box}.querySelector('.xt-field[data-name="Results"]').value === "4"`, { what: "the result in the palette" });
});

test("a browser part shows its page, and JavaScript runs inside it", { skip }, async () => {
  // PRT-11: htmlText in a sandboxed frame; when it has loaded, the stack
  // asks the page for text with do ... as javascript in browser.
  const page = await pageWith(`create browser "Web"
set the rect of browser "Web" to "10,10,300,120"
set the htmlText of browser "Web" to "<p id=x>hello from inside</p>"
on browserDocumentLoadComplete
  do "document.getElementById('x').textContent" as javascript in browser "Web"
  put "inside: " & the result
end browserDocumentLoadComplete`);
  await waitForMessage(page, "inside: hello from inside");
  const frames = await page.eval(`document.querySelectorAll("iframe.xt-browser-frame[sandbox]").length`);
  assert.equal(frames, 1);
});

test("a link to a place in a browser part's htmlText scrolls there and keeps the page", { skip }, async () => {
  // PRT-15: a page given as text has no address of its own, so "#end"
  // would load the surrounding page's address and leave the part blank.
  const page = await pageWith(`create browser "Web"
set the rect of browser "Web" to "10,10,300,120"
set the htmlText of browser "Web" to "<a id=go href='#end'>down</a><div style='height:2000px'></div><p id=end>here</p>"
on browserDocumentLoadComplete
  do "document.getElementById('go').click(); 'clicked'" as javascript in browser "Web"
  do "document.getElementById('end') ? (scrollY > 0) : 'gone'" as javascript in browser "Web"
  put "scrolled: " & the result
end browserDocumentLoadComplete`);
  await waitForMessage(page, "scrolled: true");
});

test("a player is a video element that stays across redraws", { skip }, async () => {
  const page = await pageWith(`create player "Song"
set the rect of player "Song" to "10,10,210,130"
set the filename of player "Song" to "data:audio/wav;base64,UklGRiQAAABXQVZFZm10IBAAAAABAAEAQB8AAEAfAAABAAgAZGF0YQAAAAA="
create button "Redraw"
set the rect of button "Redraw" to "10,150,110,174"
set the script of button "Redraw" to "on mouseUp; set the label of me to again; end mouseUp"`);
  // PLY-5: our own controller, not the browser's.
  const first = await page.eval(`(() => { const v = document.querySelector("video.xt-player-media"); v.dataset.mark = "kept"; return [v.controls, !!v.parentElement.querySelector(".xt-player-bar"), v.src.slice(0, 14)].join(" "); })()`);
  assert.equal(first, "false true data:audio/wav");
  await page.click(`.xt-button`);
  await page.waitFor(`[...document.querySelectorAll(".xt-button")].some((b) => b.textContent === "again")`, { what: "the redraw" });
  assert.equal(await page.eval(`document.querySelector("video.xt-player-media").dataset.mark`), "kept");
});

test("a webVideo shows the site's own player, only where web addresses may be used", { skip }, async () => {
  // PLY-9: the test's Chrome resolves no host names, so the site is
  // never reached; only the frame's address is checked.
  const page = await pageWith(`on playerError pWhy
  put "error:" && pWhy
end playerError
create webVideo "Clip"
set the rect of webVideo "Clip" to "10,10,330,190"
set the filename of webVideo "Clip" to "https://youtu.be/aqz-KE-bpKQ"
create button "Low"
set the rect of button "Low" to "10,200,110,224"
set the script of button "Low" to "on mouseUp; set the userLevel to 5; end mouseUp"
create button "Other"
set the rect of button "Other" to "120,200,220,224"
set the script of button "Other" to "on mouseUp; set the userLevel to 6; set the filename of webVideo 1 to " & quote & "https://example.com/movie" & quote & "; end mouseUp"
put "made"
hide message box`);
  await waitForMessage(page, "made");
  await page.waitFor(`document.querySelector("iframe.xt-web-video")?.src`, { what: "the frame" });
  const src = await page.eval(`document.querySelector("iframe.xt-web-video").src`);
  assert.match(src, /^https:\/\/www\.youtube-nocookie\.com\/embed\/aqz-KE-bpKQ\?enablejsapi=1/);
  // Not our controller: the site's own.
  assert.equal(await page.eval(`document.querySelectorAll(".xt-player-bar").length`), 0);
  // Below level 6 it isn't loaded.
  await page.click('[data-name="Low"]');
  await page.waitFor(`!document.querySelector("iframe.xt-web-video").getAttribute("src")`, { what: "the frame emptied" });
  assert.match(await page.eval(`document.querySelector("iframe.xt-web-video").srcdoc`), /user level 6/);
  // An address no video site has.
  await page.click('[data-name="Other"]');
  await waitForMessage(page, "error: not a video site's page");
});

/** A WAV file of silence, as a data: address. */
function silentWav(seconds) {
  const rate = 8000;
  const n = Math.round(rate * seconds);
  const b = Buffer.alloc(44 + n, 128);
  b.write("RIFF", 0);
  b.writeUInt32LE(36 + n, 4);
  b.write("WAVEfmt ", 8);
  b.writeUInt32LE(16, 16);
  b.writeUInt16LE(1, 20);
  b.writeUInt16LE(1, 22);
  b.writeUInt32LE(rate, 24);
  b.writeUInt32LE(rate, 28);
  b.writeUInt16LE(1, 32);
  b.writeUInt16LE(8, 34);
  b.write("data", 36);
  b.writeUInt32LE(n, 40);
  return `data:audio/wav;base64,${b.toString("base64")}`;
}

test("a player reports its duration, and callbacks and playStopped arrive while it plays", { skip }, async () => {
  const page = await pageWith(`create player "Tick"
set the filename of player "Tick" to "${silentWav(1)}"
set the callbacks of player "Tick" to "200,halfway"
on halfway
  put "callback"
end halfway
on playStopped
  put "stopped at " & the currentTime of player "Tick"
  put "media" && the mediaTypes of player "Tick" && the trackCount of player "Tick"
end playStopped
create button "Go"
set the rect of button "Go" to "10,150,110,174"
set the script of button "Go" to "on mouseUp; start player 1; end mouseUp"
put "ready"`);
  // The click waits for the script, as the other tests' do: on a slow
  // machine it could land before the button is there, and nothing played.
  await waitForMessage(page, "ready");
  // Started from a real click: browsers play only after the person acts.
  await page.click(".xt-button");
  // Real playback: on a busy CI machine with no sound device it can start
  // late, so these waits are generous.
  await waitForMessage(page, "callback", 20000);
  // PLY-4: in the timeScale's units, milliseconds here.
  await waitForMessage(page, "stopped at 1000", 20000);
  const duration = await page.eval(`document.querySelector("video.xt-player-media").duration`);
  assert.equal(Math.round(duration), 1);
  // PLY-7: a sound file is sound, one kind of media.
  await waitForMessage(page, "media audio 1");
});

test("a mirrored player flips its picture, and its badge shows the controller", { skip }, async () => {
  // PLY-10, PLY-11.
  const page = await pageWith(`create player "Tick"
set the rect of player "Tick" to "10,10,330,130"
set the mirrored of player "Tick" to true
set the showController of player "Tick" to false
set the showBadge of player "Tick" to true
put "ready"`);
  await waitForMessage(page, "ready");
  await page.waitFor(`getComputedStyle(document.querySelector("video.xt-player-media")).transform.startsWith("matrix(-1")`, { what: "the flipped picture" });
  assert.equal(await page.eval(`getComputedStyle(document.querySelector(".xt-player-bar")).display`), "none");
  await page.click(".xt-player-badge");
  await page.waitFor(`getComputedStyle(document.querySelector(".xt-player-bar")).display !== "none"`, { what: "the controller" });
  assert.equal(await page.eval(`getComputedStyle(document.querySelector(".xt-player-badge")).display`), "none");
});

test("a player's controller plays, scrubs, and selects with Shift, in timeScale units", { skip }, async () => {
  // PLY-4, PLY-5.
  const page = await pageWith(`create player "Tick"
set the rect of player "Tick" to "10,10,330,130"
set the filename of player "Tick" to "${silentWav(2)}"
set the showSelection of player "Tick" to true
set the script of player "Tick" to "on playStarted; put the timeScale of me; end playStarted" & return & "on currentTimeChanged pAt; put " & quote & "at " & quote & " & pAt; end currentTimeChanged" & return & "on selectionChanged; put " & quote & "chose " & quote & " & the startTime of me & comma & the endTime of me; end selectionChanged"
put "ready"`);
  await waitForMessage(page, "ready");
  await page.waitFor(`Number.isFinite(document.querySelector("video.xt-player-media")?.duration)`, { what: "the media", timeout: 10000 });
  await page.eval(`window.pauses = 0; document.querySelector("video.xt-player-media").addEventListener("pause", () => { window.pauses += 1; });`);
  await page.click('.xt-player-bar [aria-label="Play"]');
  await waitForMessage(page, "1000", 10000);
  // PLY-1: it goes on playing, through redraws, till Pause is clicked.
  await page.send("Input.dispatchMouseEvent", { type: "mouseMoved", x: 60, y: 60 });
  await page.waitFor(`document.querySelector("video.xt-player-media").currentTime > 0.3`, { what: "the player playing on" });
  assert.equal(await page.eval("window.pauses"), 0);
  // PLY-4: a press on the icon lasting some frames still counts, though the
  // controller redraws each frame while it plays.
  const pause = await page.center('.xt-player-bar [aria-label="Pause"]');
  await page.mouse("mousePressed", pause.x - 3, pause.y);
  await page.eval("new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(() => requestAnimationFrame(done))))");
  await page.mouse("mouseReleased", pause.x - 3, pause.y);
  // The browser tells of it (its "pause" event) a moment after it stops.
  await page.waitFor(`window.pauses > 0 && document.querySelector("video.xt-player-media").paused`, { what: "the player paused" });
  assert.ok((await page.eval(`document.querySelector("video.xt-player-media").currentTime`)) < 1.9);
  assert.equal(await page.eval("window.pauses"), 1);
  const r = JSON.parse(await page.eval(`JSON.stringify(document.querySelector(".xt-player-track").getBoundingClientRect())`));
  const press = async (fromF, toF, modifiers = 0) => {
    const y = r.y + r.height / 2;
    await page.send("Input.dispatchMouseEvent", { type: "mouseMoved", x: r.x + r.width * fromF, y, button: "none", modifiers });
    await page.send("Input.dispatchMouseEvent", { type: "mousePressed", x: r.x + r.width * fromF, y, button: "left", buttons: 1, clickCount: 1, modifiers });
    await page.send("Input.dispatchMouseEvent", { type: "mouseMoved", x: r.x + r.width * toF, y, button: "left", buttons: 1, modifiers });
    await page.send("Input.dispatchMouseEvent", { type: "mouseReleased", x: r.x + r.width * toF, y, button: "left", buttons: 0, clickCount: 1, modifiers });
  };
  // Half way along a two-second sound: about 1000.
  await press(0.25, 0.5);
  await page.waitFor(`(window.xtUi?.puts ?? []).some((m) => /^at (9\\d\\d|10\\d\\d)$/.test(m))`, { what: "currentTimeChanged near 1000" });
  // Shift-drag from a quarter to three quarters: about 500 to 1500.
  await press(0.25, 0.75, 8);
  await page.waitFor(`(window.xtUi?.puts ?? []).some((m) => /^chose (4|5)\\d\\d,1(4|5)\\d\\d$/.test(m))`, { what: "selectionChanged" });
  // Drawn on the next frame, so it may come just after the message.
  await page.waitFor(`document.querySelector(".xt-player-selection").hidden === false`, { what: "the selection shown" });
});

test("dropping text on a card sends dragEnter and dragDrop with the dragData", { skip }, async () => {
  // DRG-2: a real drag of text, through Chrome's input events.
  const page = await pageWith(`set the script of this card to "on dragEnter" & return & "set the acceptDrop to true" & return & "end dragEnter" & return & "on dragDrop" & return & "put " & quote & "dropped: " & quote & " & the dragData[" & quote & "text" & quote & "]" & return & "end dragDrop"`);
  const [x, y] = JSON.parse(
    await page.eval(`(() => { const r = document.querySelector(".xt-card").getBoundingClientRect(); return JSON.stringify([r.x + 40, r.y + 40]); })()`),
  );
  const data = { items: [{ mimeType: "text/plain", data: "hello there" }], dragOperationsMask: 1 };
  await page.send("Input.dispatchDragEvent", { type: "dragEnter", x, y, data });
  await new Promise((r) => setTimeout(r, 200));
  await page.send("Input.dispatchDragEvent", { type: "dragOver", x, y, data });
  await new Promise((r) => setTimeout(r, 100));
  await page.send("Input.dispatchDragEvent", { type: "drop", x, y, data });
  await waitForMessage(page, "dropped: hello there");
});

test("a QuickDraw picture dropped on a card is imported and shown", { skip }, async () => {
  // IMG-22: a .pict file (its 512-byte header, then a version 1 picture of
  // 10 by 10 with a black square) dropped from the desktop; the card's
  // dragDrop imports it, and the page shows it as PNG.
  const file = join(dir, "square.pict");
  const picture = [0, 0, 0, 0, 0, 0, 0, 10, 0, 10, 0x11, 0x01, 0x31, 0, 0, 0, 0, 0, 5, 0, 5, 0xff];
  writeFileSync(file, Uint8Array.from([...new Array(512).fill(0), ...picture]));
  const page = await pageWith(`set the script of this card to "on dragEnter" & return & "set the acceptDrop to true" & return & "end dragEnter" & return & "on dragDrop" & return & "import paint from file the dragData[files]" & return & "put the short name of it && the width of it" & return & "end dragDrop"`);
  const [x, y] = JSON.parse(
    await page.eval(`(() => { const r = document.querySelector(".xt-card").getBoundingClientRect(); return JSON.stringify([r.x + 40, r.y + 40]); })()`),
  );
  const data = { items: [], files: [file], dragOperationsMask: 1 };
  await page.send("Input.dispatchDragEvent", { type: "dragEnter", x, y, data });
  await new Promise((r) => setTimeout(r, 200));
  await page.send("Input.dispatchDragEvent", { type: "dragOver", x, y, data });
  await new Promise((r) => setTimeout(r, 100));
  await page.send("Input.dispatchDragEvent", { type: "drop", x, y, data });
  await waitForMessage(page, "square.pict 10");
  await page.waitFor(`[...document.querySelectorAll(".xt-card img")].some((i) => i.src.startsWith("data:image/png") && i.complete && i.naturalWidth === 10)`, {
    what: "the picture drawn as PNG",
  });
});

test("a drag that starts in a stack sends its messages, in order, and a field takes its text", { skip }, async () => {
  // DRG-3 to DRG-5.
  const page = await pageWith(`global gLog
create button "From"
set the rect of button "From" to "20,20,120,50"
set the script of button "From" to "global gLog" & return & "on dragStart; put start & space after gLog; set the dragData[text] to hello; end dragStart" & return & "on dragEnd; put end & space & the dragAction & space after gLog; end dragEnd" & return & "on mouseUp; put up & space after gLog; end mouseUp" & return & "on mouseRelease; put released & space after gLog; end mouseRelease"
create button "To"
set the rect of button "To" to "20,80,120,110"
set the script of button "To" to "global gLog" & return & "on dragEnter; put enter & space after gLog; set the acceptDrop to true; end dragEnter" & return & "on dragLeave; put leave & space after gLog; end dragLeave" & return & "on dragDrop; put drop & space & the dragData[text] & space & the short name of the dragSource & space after gLog; end dragDrop"
create field "F"
set the rect of field "F" to "160,20,300,110"
put "abc" into field "F"
create button "Log"
set the rect of button "Log" to "20,200,300,230"
set the script of button "Log" to "global gLog" & return & "on mouseUp; set the label of me to gLog; put empty into gLog; end mouseUp"
hide message box`);
  const middle = async (name) => JSON.parse(await page.eval(`JSON.stringify((({ left, top, width, height }) => [left + width / 2, top + height / 2])(document.querySelector('[data-name="${name}"]').getBoundingClientRect()))`));
  const mouse = (type, [x, y], buttons) => page.send("Input.dispatchMouseEvent", { type, x, y, button: "left", buttons, clickCount: 1 });
  const logged = async (text) => {
    await page.click('[data-name="Log"]');
    await page.waitFor(`document.querySelector('[data-name="Log"]').textContent.trim() === ${JSON.stringify(text)}`, { what: text });
  };
  const ghost = `document.querySelector(".xt-drag-ghost")`;
  const from = await middle("From");
  const drag = async () => {
    await mouse("mousePressed", from, 1);
    await mouse("mouseMoved", [from[0] + 2, from[1]], 1);
    assert.equal(await page.eval(`!!${ghost}`), false); // under the dragDelta
    await mouse("mouseMoved", [from[0] + 8, from[1]], 1);
    await page.waitFor(`${ghost}?.textContent === "hello"`, { what: "what is dragged, by the pointer" });
  };
  await drag();
  await mouse("mouseMoved", await middle("To"), 1);
  await mouse("mouseReleased", await middle("To"), 0);
  await page.waitFor(`!${ghost}`, { what: "the end" });
  await logged("start enter drop hello From end copy");
  // Over it and away; nothing takes the drop.
  await drag();
  await mouse("mouseMoved", await middle("To"), 1);
  const nowhere = await middle("Log");
  await mouse("mouseMoved", nowhere, 1);
  await mouse("mouseReleased", nowhere, 0);
  await logged("start enter leave end none");
  // Given up with Escape.
  await drag();
  await mouse("mouseMoved", await middle("To"), 1);
  await page.key("Escape");
  await page.waitFor(`!${ghost}`, { what: "the drag given up" });
  await mouse("mouseReleased", await middle("To"), 0);
  await logged("start enter end none");
  // An unlocked field takes the text, with no script; a click is a click.
  await drag();
  await mouse("mouseMoved", await middle("F"), 1);
  await mouse("mouseReleased", await middle("F"), 0);
  await page.waitFor(`["abchello", "helloabc"].includes(document.querySelector('[data-name="F"]').value)`, { what: "the text dropped" });
  await page.click('[data-name="From"]');
  await logged("start end copy up");
});

test("a drag that a front script follows copies a control to another stack, in use or being edited", { skip }, async () => {
  // DRG-8, EVT-27, CPY-13: as the maintainer's SVG Icon Browser does it.
  // The front script notes the stack under the pointer, and dragEnd, which
  // comes after the release, copies the control there.
  for (const tool of ["browse", "pointer"]) {
    const page = await pageWith(`create stack "To"
set the rect of stack "To" to "20,60,260,260"
create stack "Glyphs"
create button "Watch"
hide button "Watch"
set the script of button "Watch" to "global gTo" & return & "on dragMove; put the mouseStack into gTo; end dragMove"
create button "Glyph"
set the rect of button "Glyph" to "20,20,120,50"
set the script of button "Glyph" to "global gTo" & return & "on mouseDown; set the dragData[" & quote & "private" & quote & "] to 1; end mouseDown" & return & "on dragStart; insert script of button " & quote & "Watch" & quote & " into front; end dragStart" & return & "on dragEnd; remove script of button " & quote & "Watch" & quote & " from front; if gTo is not empty then; copy me to stack gTo; set the defaultStack to gTo; set the loc of it to the mouseLoc; put gTo; end if; end dragEnd" & return & "on mouseUp; put the mouseStack && the short name of the mouseControl; end mouseUp"
palette stack "Glyphs"
set the rect of stack "Glyphs" to "400,60,600,200"
hide message box
go stack "To"
choose ${tool} tool`);
    const at = async (selector) => JSON.parse(await page.eval(`JSON.stringify((({ left, top, width, height }) => [Math.round(left + width / 2), Math.round(top + height / 2)])(document.querySelector('${selector}').getBoundingClientRect()))`));
    const mouse = (type, [x, y], buttons) => page.send("Input.dispatchMouseEvent", { type, x, y, button: "left", buttons, clickCount: 1 });
    // A click first: what is under the pointer is known in mouseUp.
    await page.click('[data-name="Glyph"]');
    await waitForMessage(page, "Glyphs Glyph");
    const from = await at('[data-name="Glyph"]');
    const card = JSON.parse(await page.eval(`JSON.stringify((({ left, top }) => [left, top])([...document.querySelectorAll(".xt-window")].find((w) => w.querySelector(".xt-title")?.textContent === "To").querySelector(".xt-card").getBoundingClientRect()))`));
    const to = [Math.round(card[0] + 100), Math.round(card[1] + 80)];
    await mouse("mousePressed", from, 1);
    await mouse("mouseMoved", [from[0] - 10, from[1]], 1);
    await page.waitFor(`document.querySelector(".xt-drag-ghost")`, { what: "the drag" });
    for (const x of [2, 1, 0]) {
      await mouse("mouseMoved", [to[0] + x, to[1]], 1);
      await new Promise((r) => setTimeout(r, 40));
    }
    await mouse("mouseReleased", to, 0);
    await waitForMessage(page, "To");
    const [x, y] = await at(`[data-name="Glyph"][data-ref$="stack id 2"]`);
    assert.ok(Math.abs(x - to[0]) <= 1 && Math.abs(y - to[1]) <= 1, `${tool}: dropped at ${to}, shown at ${x},${y}`);
  }
});

test("an icon dragged from the SVG Icon Browser goes into a stack that can be edited, and nowhere else", { skip }, async () => {
  // IDE-26, IDE-27: dropped while browsing, it is selected with the
  // pointer tool; a palette, a stack that can't be modified, and a drag
  // given up with Escape get nothing.
  const page = await pageWith(`set the rect of this stack to "20,30,260,240"
set the name of this stack to "To"
create stack "Shut"
set the rect of stack "Shut" to "290,30,560,150"
create stack "Bar"
set the rect of stack "Bar" to "290,180,560,290"
palette stack "Bar"
create button "Tell"
set the rect of button "Tell" to 10,10,90,34
set the script of button "Tell" to "on mouseUp; put the number of graphics of card 1 of stack " & quote & "To" & quote & " && the number of graphics of card 1 of stack " & quote & "Shut" & quote & " && the number of graphics of card 1 of stack " & quote & "Bar" & quote & " && the tool; end mouseUp"
set the cantModify of stack "Shut" to true
hide message box
xtShowPalette "icons", "SVG Icon Browser"
set the topLeft of stack "SVG Icon Browser" to 600,40
go stack "To"
choose browse tool
put the mode of stack "SVG Icon Browser" && (the number of lines of field "Names" of card 1 of stack "SVG Icon Browser" > 50)`);
  await waitForMessage(page, "4 true");
  const box = (selector) => page.eval(`JSON.stringify((({ left, top, width, height }) => [left, top, width, height].map(Math.round))((${selector}).getBoundingClientRect()))`).then(JSON.parse);
  const card = (name) => box(`[...document.querySelectorAll(".xt-window")].find((w) => w.querySelector(".xt-title")?.textContent === "${name}").querySelector(".xt-card")`);
  const mouse = (type, [x, y], buttons) => page.send("Input.dispatchMouseEvent", { type, x, y, button: "left", buttons, clickCount: 1 });
  const [gl, gt, gw, gh] = await box(`document.querySelector('[data-name="Glyph"]')`);
  const from = [gl + gw / 2, gt + gh / 2];
  const dragTo = async (to, escape = false) => {
    await mouse("mousePressed", from, 1);
    // The picture of the icon is made first.
    await new Promise((r) => setTimeout(r, 400));
    await mouse("mouseMoved", [from[0] - 12, from[1]], 1);
    await page.waitFor(`document.querySelector(".xt-drag-ghost")`, { what: "the drag" });
    for (const x of [2, 1, 0]) {
      await mouse("mouseMoved", [to[0] + x, to[1]], 1);
      await new Promise((r) => setTimeout(r, 60));
    }
    if (escape) await page.send("Input.dispatchKeyEvent", { type: "keyDown", key: "Escape", code: "Escape", windowsVirtualKeyCode: 27 });
    await mouse("mouseReleased", to, 0);
    await new Promise((r) => setTimeout(r, 400));
  };
  const inside = async (name) => {
    const [l, t] = await card(name);
    return [l + 150, t + 60];
  };
  const tell = (expected) => page.click('[data-name="Tell"]').then(() => waitForMessage(page, expected));
  await dragTo(await inside("Shut"));
  await dragTo(await inside("Bar"));
  const to = await inside("To");
  await dragTo(to, true);
  await tell("0 0 0 browse tool");
  await dragTo(to);
  await tell("1 0 0 pointer tool");
  // Again, now that the stack is being edited.
  await dragTo([to[0] - 80, to[1] + 80]);
  await tell("2 0 0 pointer tool");
  const [l, t, w, h] = await box(`document.querySelectorAll('.xt-editing [data-ref^="graphic"]')[0]`);
  assert.ok(Math.abs(l + w / 2 - to[0]) <= 1 && Math.abs(t + h / 2 - to[1]) <= 1, `dropped at ${to}, shown at ${[l, t, w, h]}`);
  if (process.env.XT_SHOT) {
    const { data } = await page.send("Page.captureScreenshot", { format: "png" });
    writeFileSync(`${process.env.XT_SHOT}-glyphs.png`, Buffer.from(data, "base64"));
  }
  const errors = (await consoleLines(page)).filter((line) => /error/i.test(line));
  assert.deepEqual(errors, []);
});

test("the SVG Icon Browser finds icons by name, shows a set a script added, and makes an SVG file of one", { skip }, async () => {
  // IDE-26.
  const page = await pageWith(`xtShowPalette "icons", "SVG Icon Browser"
put the long id of card 1 of stack "SVG Icon Browser" into tCard
put "brush" into field "Search" of tCard
dispatch "gbFilter" to tCard
put field "Count" of tCard && the iconPresetName of widget "Glyph" of tCard into tFound
put empty into field "Search" of tCard
put "M0 0H4V4Z" into tIcons["One"]
put "M0 0H5V5Z" into tIcons["Two"]
addIconFamily "Mine", tIcons
dispatch "gbShowFamily" to tCard with "Mine"
put tFound && the label of button "Family" of tCard && field "Count" of tCard && the iconPath of widget "Glyph" of tCard
put value("gbIconSVG(" & quote & "M2 4H12V10H2Z" & quote & ",true)", tCard)
put "bad:" & value("gbIconSVG(" & quote & "M0 0');alert('" & quote & ",false)", tCard)`);
  await waitForMessage(page, "3 OXTide/Airbrush Mine 2 M0 0H4V4Z");
  await waitForMessage(page, '<svg xmlns="http://www.w3.org/2000/svg" viewBox="2 4 10 6"><path d="M2 4H12V10H2Z" transform="matrix(1 0 0 -1 0 14)"/></svg>\n');
  await waitForMessage(page, "bad:");
});

test("an option menu that isn't opaque keeps its body, so a white label can be read", { skip }, async () => {
  // BTN-23, as OXT-Beyond draws one.
  const page = await pageWith(`create button "Menu"
set the style of button "Menu" to "menu"
set the menuMode of button "Menu" to "option"
set the backColor of button "Menu" to "0,0,0"
set the opaque of button "Menu" to false
create button "Push"
set the backColor of button "Push" to "0,0,0"
set the opaque of button "Push" to false`);
  const color = (name) => page.eval(`getComputedStyle(document.querySelector('[data-name="${name}"]')).backgroundColor`);
  assert.equal(await color("Menu"), "rgb(0, 0, 0)");
  assert.equal(await color("Push"), "rgba(0, 0, 0, 0)");
});

test("the Image Library places pictures, makes them buttons' icons, and keeps libraries of one's own", { skip }, async () => {
  // IDE-29, IDE-30.
  const page = await pageWith(`set the rect of this stack to "560,40,860,300"
set the name of this stack to "To"
create button "Btn"
set the rect of button "Btn" to 160,20,260,90
create stack "Bar"
set the rect of stack "Bar" to "560,350,860,440"
create button "Tell"
set the rect of button "Tell" to 10,10,90,34
set the script of button "Tell" to "on mouseUp; put the icon of button 1 of card 1 of stack " & quote & "To" & quote & " && the number of images of card 1 of stack " & quote & "To" & quote & " && the substacks of stack " & quote & "To" & quote & " into t; if there is a stack " & quote & "Resources" & quote & " then put space & the number of images of card 1 of stack " & quote & "Resources" & quote & " after t; put t; end mouseUp"
palette stack "Bar"
xtShowPalette "images", "Image Library"
set the rect of stack "Image Library" to "20,24,340,300"
hide message box
go stack "To"
choose browse tool`);
  const middle = (name) => page.eval(`(() => { const r = document.querySelector('[data-name="${name}"]').getBoundingClientRect(); return [r.left + r.width / 2, r.top + r.height / 2]; })()`);
  await page.waitFor(`!!document.querySelector('[data-name="cell 4"]')`, { what: "the pictures" });
  const drag = async (from, [x, y]) => {
    const [sx, sy] = await middle(from);
    await page.mouse("mousePressed", sx, sy);
    await new Promise((r) => setTimeout(r, 200));
    await page.mouse("mouseMoved", sx + 10, sy + 10, { buttons: 1 });
    await page.waitFor(`document.querySelector(".xt-drag-ghost")`, { what: "the drag" });
    for (const d of [2, 1, 0]) {
      await page.mouse("mouseMoved", x + d, y, { buttons: 1 });
      await new Promise((r) => setTimeout(r, 60));
    }
    await page.mouse("mouseReleased", x, y);
    await new Promise((r) => setTimeout(r, 400));
  };
  const tell = async (expected) => {
    await page.eval("xtUi.puts.length = 0");
    await page.click('[data-name="Tell"]');
    await waitForMessage(page, expected);
  };
  const btn = await middle("Btn");
  await drag("cell 2", btn);
  await tell("200001 0 Resources 1");
  // Dropped again, the same picture isn't kept twice.
  await drag("cell 2", btn);
  await tell("200001 0 Resources 1");
  await drag("cell 3", btn);
  await tell("200002 0 Resources 2");
  await drag("cell 4", [btn[0], btn[1] + 120]);
  await tell("200002 1 Resources 2");
  // A double-click places one in the middle of the card.
  const [cx, cy] = await middle("cell 5");
  for (const clickCount of [1, 2]) {
    await page.mouse("mousePressed", cx, cy, { clickCount });
    await page.mouse("mouseReleased", cx, cy, { clickCount });
  }
  await new Promise((r) => setTimeout(r, 300));
  await tell("200002 2 Resources 2");
  await page.click('[data-name="Next"]');
  await page.waitFor(`/^(?!1 -).* of 507/.test(document.querySelector('[data-name="Range"]').value.trim())`, { what: "the next page" });
  if (process.env.XT_SHOT) {
    const { data } = await page.send("Page.captureScreenshot", { format: "png" });
    writeFileSync(`${process.env.XT_SHOT}-images.png`, Buffer.from(data, "base64"));
  }
  // A library of one's own: made, filled with the image just placed (it is
  // selected), emptied, filled again, and saved in OpenXTalk's format.
  const library = async (item) => {
    const [x, y] = await page.eval(`(() => { const r = document.querySelector('[data-name="Library"]').getBoundingClientRect(); return [r.right - 6, r.top + r.height / 2]; })()`);
    await page.mouse("mousePressed", x, y);
    await page.mouse("mouseReleased", x, y);
    await page.waitFor(`document.querySelector(".xt-menu-item")`, { what: "the Library menu" });
    await page.click({ selector: ".xt-menu-item", text: item });
  };
  const press = async (label) => {
    await page.waitFor(`document.querySelector("dialog[open]")`, { what: `the dialog with ${label}` });
    await page.click({ selector: "dialog[open] button", text: label });
    await page.waitFor(`!document.querySelector("dialog[open]")`, { what: "the dialog closed" });
  };
  const range = (text) => page.waitFor(`document.querySelector('[data-name="Range"]').value.trim() === "${text}"`, { what: text });
  await library("New Library...");
  await press("OK");
  await range("No pictures");
  await library("Add the Selected Images");
  await range("1 - 1 of 1");
  await library("Remove the Picture...");
  await press("Remove");
  await range("No pictures");
  await library("Add the Selected Images");
  await range("1 - 1 of 1");
  assert.match(await page.eval("xtUnsavedStacks()"), /^My Images$/m);
  // STA-29: a web page offers what was saved as a download.
  await page.eval(`globalThis.offered = []; HTMLAnchorElement.prototype.click = function () { offered.push(this.download); }`);
  await library("Save Library As...");
  await press("OK");
  await page.waitFor(`offered[0] === "My Images.oxtstack"`, { what: "the saved library" });
  assert.doesNotMatch(await page.eval("xtUnsavedStacks()"), /My Images|Image Library/);
  await library("Save the Picture As...");
  await press("OK");
  await page.waitFor(`offered[1] === "MetaCard icon 305.png"`, { what: "the saved picture" });
  // A picture of the library keeps its number as an icon, if it is free.
  await drag("cell 1", btn);
  await tell("200003 2 Resources 3");
  const errors = (await consoleLines(page)).filter((line) => /error|warning/i.test(line));
  assert.deepEqual(errors, []);
});

test("the Image Library has the HyperCard icons, which keep their numbers on a button", { skip }, async () => {
  // HCI-3.
  const page = await pageWith(`set the rect of this stack to "560,40,860,300"
set the name of this stack to "To"
create button "Btn"
set the rect of button "Btn" to 160,20,260,90
create button "Tell"
set the rect of button "Tell" to 10,10,90,34
set the script of button "Tell" to "on mouseUp; put the icon of button 1 && the short id of image 1 of card 1 of stack " & quote & "Resources" & quote & " && (the svgXML of image 1 of card 1 of stack " & quote & "Resources" & quote & " is not empty); end mouseUp"
xtShowPalette "images", "Image Library"
set the rect of stack "Image Library" to "20,24,340,300"
hide message box
dispatch "ilShowSet" to card 1 of stack "Image Library" with "pack hypercard"
put the number of lines of xtPackNumbers("hypercard") && the label of button "Set" of card 1 of stack "Image Library" && the tooltip of image "cell 1" of group "Grid" of card 1 of stack "Image Library" into tSaid
go stack "To"
choose browse tool
put tSaid`);
  await waitForMessage(page, "183 HyperCard Icons -3970 Font Suitcase");
  await page.click('[data-name="Search"] textarea, textarea[data-name="Search"], input[data-name="Search"]');
  await page.send("Input.insertText", { text: "white home" });
  await page.waitFor(`document.querySelector('[data-name="cell 1"]')?.dataset.toolTip === "20098 White Home"`, { what: "the icons found by name" });
  if (process.env.XT_SHOT) {
    const { data } = await page.send("Page.captureScreenshot", { format: "png" });
    writeFileSync(`${process.env.XT_SHOT}-hci.png`, Buffer.from(data, "base64"));
  }
  const middle = (name) => page.eval(`(() => { const r = document.querySelector('[data-name="${name}"]').getBoundingClientRect(); return [r.left + r.width / 2, r.top + r.height / 2]; })()`);
  const [sx, sy] = await middle("cell 1");
  const [x, y] = await middle("Btn");
  await page.mouse("mousePressed", sx, sy);
  await new Promise((r) => setTimeout(r, 200));
  await page.mouse("mouseMoved", sx + 10, sy + 10, { buttons: 1 });
  await page.waitFor(`document.querySelector(".xt-drag-ghost")`, { what: "the drag" });
  for (const d of [2, 1, 0]) {
    await page.mouse("mouseMoved", x + d, y, { buttons: 1 });
    await new Promise((r) => setTimeout(r, 60));
  }
  await page.mouse("mouseReleased", x, y);
  await new Promise((r) => setTimeout(r, 400));
  await page.click('[data-name="Tell"]');
  await waitForMessage(page, "20098 20098 true");
});

// TWO-1 to TWO-3: black and white line art in the look's colors.
test("black and white pictures follow the look, imported ones by themselves", { skip }, async () => {
  const page = await pageWith(`hide message box
set the rect of this stack to 60,60,460,300
set the stackAppearance of this stack to "light"
create image "Ink"
set the rect of image "Ink" to 20,20,60,60
repeat 800 times
  put numToByte(0) & numToByte(0) & numToByte(0) & numToByte(0) after tHalf
end repeat
repeat 800 times
  put numToByte(0) & numToByte(255) & numToByte(255) & numToByte(255) after tHalf
end repeat
set the imageData of image "Ink" to tHalf
export image "Ink" to file "ink.png" as PNG
import paint from file "ink.png"
set the name of it to "Imported"
set the rect of it to 80,20,120,60
put the followColors of image "Imported" && the followColors of image "Ink" into tSaid
set the imageData of image "Ink" to numToByte(0) & numToByte(200) & numToByte(0) & numToByte(0) & char 5 to -1 of tHalf
export image "Ink" to file "red.png" as PNG
import paint from file "red.png"
put space & the followColors of it after tSaid
delete it
repeat for each item tNumber in "125,128,1003,1016,2002,20098"
  create image ("i" & tNumber)
  set the rect of it to 32,32,64,64
  set the svgXML of it to textDecode(xtPackPicture("hypercard", tNumber), "UTF-8")
  set the followColors of it to true
  set the visible of it to false
  put the id of it into tId
  create button ("b" & tNumber)
  set the icon of it to tId
  add 1 to tCount
  set the rect of it to 20 + tCount * 56 - 56, 90, 70 + tCount * 56 - 56, 140
  if tCount mod 2 is 0 then set the opaque of it to false
  if tCount is 6 then set the colors of it to "white" & return & "navy"
end repeat
set the stackAppearance of this stack to "dark"
put tSaid`);
  await waitForMessage(page, "true false false");
  const pixel = (name, x, y) => page.eval(`(async () => {
    const el = document.querySelector('[data-name="${name}"]');
    const img = el.matches("img") ? el : el.querySelector("img");
    await img.decode();
    const c = Object.assign(document.createElement("canvas"), { width: 40, height: 40 });
    const g = c.getContext("2d");
    g.drawImage(img, 0, 0, 40, 40);
    return [...g.getImageData(${x}, ${y}, 1, 1).data].slice(0, 3).join();
  })()`);
  if (process.env.XT_SHOT) {
    const { data } = await page.send("Page.captureScreenshot", { format: "png" });
    writeFileSync(`${process.env.XT_SHOT}-two.png`, Buffer.from(data, "base64"));
  }
  // The dark look's text and window colors; the other is as it was made.
  assert.deepEqual([await pixel("Imported", 20, 5), await pixel("Imported", 20, 35)], ["236,236,240", "30,30,32"]);
  assert.equal(await pixel("Ink", 20, 35), "255,255,255");
});

// HCI-3: 13 of them have only a number, which once left the palette stuck.
test("the Image Library places an icon without a name, and still works after a drag that failed", { skip }, async () => {
  const page = await pageWith(`set the rect of this stack to "560,40,860,300"
set the name of this stack to "To"
xtShowPalette "images", "Image Library"
set the rect of stack "Image Library" to "20,24,340,300"
hide message box
dispatch "ilShowSet" to card 1 of stack "Image Library" with "pack hypercard"
go stack "To"
-- As a drag that stopped halfway leaves it.
set the name of image "Carrier" of card 1 of stack "Image Library" to "Left over"
choose pointer tool
put "ready"`);
  await waitForMessage(page, "ready");
  const at = { x: 0, y: 0 };
  for (const number of ["3071", "20098"]) {
    await page.click('textarea[data-name="Search"], [data-name="Search"] textarea, input[data-name="Search"]');
    await page.eval(`document.activeElement.select()`);
    await page.send("Input.insertText", { text: number });
    await page.waitFor(`(document.querySelector('[data-name="cell 1"]')?.dataset.toolTip ?? "").startsWith("${number}")`, { what: `icon ${number}` });
    Object.assign(at, await page.eval(`(() => { const r = document.querySelector('[data-name="cell 1"]').getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2 }; })()`));
    for (const clickCount of [1, 2]) for (const type of ["mousePressed", "mouseReleased"]) await page.mouse(type, at.x, at.y, { clickCount });
    await page.waitFor(`[...document.querySelectorAll('[data-ref^="image"]')].some((e) => (e.dataset.name ?? "").startsWith("${number}") && !e.closest('[data-name="Grid"]') && e.offsetParent)`, { what: `icon ${number} placed` });
  }
});

test("the Image Library opens a library saved in OpenXTalk's format, and adds picture files to it", { skip }, async () => {
  // IDE-29. The library is saved by one page and opened by another, which
  // hasn't its stack in memory.
  const saver = await pageWith(`create stack "Kept Pictures"
set the defaultStack to "Kept Pictures"
create image "dot"
set the svgXML of image "dot" to "<svg xmlns='http://www.w3.org/2000/svg' width='20' height='30'><path d='M0 0L9 9'/></svg>"
set the id of image "dot" to 231001
set the script of this stack to "on openStack; put 1 into url " & quote & "file:ran.txt" & quote & "; end openStack"
save stack "Kept Pictures" as "kept.oxtstack"
put "saved" & the result`);
  await waitForMessage(saver, "saved");
  const kept = await saver.eval(`(async () => {
    let href;
    HTMLAnchorElement.prototype.click = function () { href = this.href; };
    xtDownloadStack("kept.oxtstack", false);
    const bytes = new Uint8Array(await (await fetch(href)).arrayBuffer());
    return btoa(String.fromCharCode(...bytes));
  })()`);
  const page = await pageWith(`xtShowPalette "images", "Image Library"
set the rect of stack "Image Library" to "20,24,340,300"
put "ready"`);
  await waitForMessage(page, "ready");
  const library = async (item) => {
    const [x, y] = await page.eval(`(() => { const r = document.querySelector('[data-name="Library"]').getBoundingClientRect(); return [r.right - 6, r.top + r.height / 2]; })()`);
    await page.mouse("mousePressed", x, y);
    await page.mouse("mouseReleased", x, y);
    await page.waitFor(`document.querySelector(".xt-menu-item")`, { what: "the Library menu" });
    await page.click({ selector: ".xt-menu-item", text: item });
    await page.waitFor(`document.querySelector("dialog[open]")`, { what: `the dialog of ${item}` });
  };
  // What the browser's own file picker does once a file is chosen.
  const choose = (name, base64) => page.eval(`(() => {
    const input = document.querySelector('dialog[open] input[type="file"]');
    const chosen = new DataTransfer();
    chosen.items.add(new File([Uint8Array.from(atob("${base64}"), (c) => c.charCodeAt(0))], "${name}"));
    input.files = chosen.files;
    input.dispatchEvent(new Event("change"));
  })()`);
  const range = (text) => page.waitFor(`document.querySelector('[data-name="Range"]').value.trim() === "${text}"`, { what: text });
  const info = () => page.eval(`document.querySelector('[data-name="Info"]').value.trim()`);
  // Adding needs a library.
  await library("Add Picture Files...");
  assert.match(await page.eval(`document.querySelector("dialog[open]").textContent`), /Make or open a library first/);
  await page.click("dialog[open] button");
  await library("Open Library...");
  await choose("kept.oxtstack", kept);
  await range("1 - 1 of 1");
  assert.equal(await page.eval(`[...document.querySelectorAll(".xt-title")].some((t) => t.textContent === "Kept Pictures")`), false, "no window of its own");
  assert.equal(await page.eval(`Object.keys(localStorage).some((k) => k.endsWith("ran.txt"))`), false, "its scripts didn't run");
  const png = Buffer.from(readFileSync(new URL("./pictures/metacard.tsv", import.meta.url), "utf8").split("\n").find((l) => l.startsWith("icon\t302\t")).split("\t")[3], "base64").toString("base64");
  await library("Add Picture Files...");
  await choose("hand.png", png);
  await range("1 - 2 of 2");
  assert.equal(await info(), "hand.png   32 x 32   id 231002");
  await library("Add Picture Files...");
  await choose("wide.svg", Buffer.from('<svg xmlns="http://www.w3.org/2000/svg" width="60" height="20"><rect width="60" height="20"/></svg>').toString("base64"));
  await range("1 - 3 of 3");
  assert.equal(await info(), "wide.svg   60 x 20   id 231003");
  // Not a picture: said, and nothing is added.
  await library("Add Picture Files...");
  await choose("notes.txt", Buffer.from("just words").toString("base64"));
  await page.waitFor(`/couldn't be read as pictures/.test(document.querySelector("dialog[open]")?.textContent)`, { what: "what couldn't be read" });
  await page.click("dialog[open] button");
  await range("1 - 3 of 3");
  const errors = (await consoleLines(page)).filter((line) => /error|warning/i.test(line));
  assert.deepEqual(errors, []);
});

test("in a native app, a palette's drag lands in the front window under it, quick or slow", { skip }, async () => {
  // DRG-9. Work is behind New, made later, where the drop is. The pointer's
  // events are made here, as WebKit sends them to the window pressed in.
  const url = autorunPage(`create stack "Work"
set the rect of stack "Work" to 500,200,900,500
create stack "New"
set the rect of stack "New" to 520,220,920,520
xtShowPalette "images", "Image Library"
set the rect of stack "Image Library" to 40,60,360,460
xtShowPalette "icons", "SVG Icon Browser"
set the topLeft of stack "SVG Icon Browser" to 40,500
open stack "swatches.xtstack.html"
palette stack "Color Swatches"
set the topLeft of stack "Color Swatches" to 960,60
go stack "New"
create stack "Teller"
set the rect of stack "Teller" to 1300,600,1500,700
create button "Tell"
set the script of it to "on mouseUp; put the number of controls of card 1 of stack " & quote & "Work" & quote & " && the number of controls of card 1 of stack " & quote & "New" & quote & " && the backColor of card 1 of stack " & quote & "New" & quote & "; end mouseUp"
create field "F" in card 1 of stack "New"
set the rect of field "F" of card 1 of stack "New" to 10,200,200,240
put "some words" into field "F" of card 1 of stack "New"
palette stack "Teller"
go stack "New"
put "set up"`);
  const file = fileURLToPath(url.replace(/#.*/, ""));
  writeFileSync(
    file,
    readFileSync(file, "utf8").replace(
      "<head>",
      `<head><script>
    window.xtNativeApp = { key: "k", menus: "", windows: true };
    window.ipc = { postMessage(text) {
      let req;
      try { req = JSON.parse(text); } catch { return; }
      if (req.op === "window") queueMicrotask(() => xtNative.reply(req.id, { ok: true, value: {
        x: 0, y: 0, frame: "0,0,0,0", screens: [{ rect: "0,0,1600,1000", working: "0,25,1600,960", scale: 2 }],
      } }));
    } };
    window.opened = [];
    const open = window.open.bind(window);
    window.open = (...args) => { const w = open(...args); opened.push(w); return w; };
  </script>`,
    ),
  );
  const page = await browser.open(url);
  await waitForMessage(page, "set up");
  const win = (title) => `opened.find((w) => !w.closed && w.document.title === ${JSON.stringify(title)})`;
  for (const [title, part] of [["Image Library", "cell 3"], ["Color Swatches", "swatch 30"], ["SVG Icon Browser", "Glyph"], ["Teller", "Tell"]]) {
    await page.waitFor(`!!${win(title)}?.document.querySelector('[data-name="${part}"]')`, { what: `${title}'s window` });
  }
  // Headless Chrome makes every window one size; the app makes each as
  // large as its stack.
  await page.eval(`(() => { for (const [title, w, h] of [["Work", 400, 300], ["New", 400, 300], ["Image Library", 320, 400], ["SVG Icon Browser", 300, 460], ["Color Swatches", 240, 400], ["Teller", 200, 100], ["Untitled", 1, 1], ["Message Box", 1, 1]]) {
    const win = opened.find((x) => !x.closed && x.document.title === title);
    Object.defineProperty(win, "innerWidth", { value: w });
    Object.defineProperty(win, "innerHeight", { value: h });
  } })()`);
  const at = { "Image Library": [40, 60], "Color Swatches": [960, 60], "SVG Icon Browser": [40, 500] };
  const send = (title, part, steps) =>
    page.eval(`(async () => {
      const w = ${win(title)};
      const el = w.document.querySelector('[data-name="${part}"]');
      const r = el.getBoundingClientRect();
      const [cx, cy] = [r.left + r.width / 2, r.top + r.height / 2];
      const go = (type, x, y, buttons, detail = 1) => (el.isConnected && type !== "pointermove" && type !== "pointerup" ? el : w).dispatchEvent(new w[type === "click" ? "MouseEvent" : "PointerEvent"](type, { bubbles: true, cancelable: true, view: w, clientX: x, clientY: y, screenX: x, screenY: y, button: type === "pointermove" ? -1 : 0, buttons, detail, pointerId: 1, isPrimary: true }));
      const wait = (ms) => new Promise((done) => setTimeout(done, ms));
      ${steps}
      await wait(400);
    })()`);
  const dragTo = (title, part, [x, y], pause) => {
    const [left, top] = at[title];
    return send(title, part, `const [tx, ty] = [${x - left}, ${y - top}];
      go("pointerdown", cx, cy, 1); await wait(${pause});
      for (const f of [0.1, 0.5, 0.9, 1]) { go("pointermove", cx + (tx - cx) * f, cy + (ty - cy) * f, 1); await wait(${pause}); }
      go("pointerup", tx, ty, 0);`);
  };
  const tell = async (expected) => {
    await page.eval("xtUi.puts.length = 0");
    await page.eval(`${win("Teller")}.document.querySelector('[data-name="Tell"]').click()`);
    await waitForMessage(page, expected);
  };
  const spot = [700, 350]; // over both stacks
  await dragTo("Image Library", "cell 3", spot, 60);
  await tell("0 2 ");
  // Quick: let go before the scripts have made it a drag.
  await dragTo("Image Library", "cell 4", spot, 0);
  await tell("0 3 ");
  await dragTo("SVG Icon Browser", "Glyph", spot, 60);
  await tell("0 4 ");
  await dragTo("SVG Icon Browser", "Glyph", spot, 0);
  await tell("0 5 ");
  await dragTo("Color Swatches", "swatch 30", [560, 260], 0);
  const color = (await page.eval(`${win("Color Swatches")}.document.querySelector('[data-name="swatch 30"]').dataset.toolTip`)).match(/\d+,\d+,\d+/)[0];
  await tell(`0 5 ${color}`);
  await dragTo("Color Swatches", "swatch none", [560, 260], 60);
  await tell("0 5 ");
  const errors = (await consoleLines(page)).filter((line) => /error/i.test(line));
  assert.deepEqual(errors, []);
});

test("what is dragged shows outside the window it started in, with the drop's action as the cursor", { skip }, async () => {
  // DRG-10, DRG-11: in the app's own window for it, or, where there is none,
  // in each stack's window at the same place on the screen.
  for (const app of [false, true]) {
    const url = autorunPage(`create stack "Work"
set the rect of stack "Work" to 500,200,900,500
create button "Move" in card 1 of stack "Work"
set the rect of button "Move" of card 1 of stack "Work" to 20,200,120,230
set the script of button "Move" of card 1 of stack "Work" to "on dragEnter; set the dragAction to move; end dragEnter"
create button "Own" in card 1 of stack "Work"
set the rect of button "Own" of card 1 of stack "Work" to 20,250,120,280
set the script of button "Own" of card 1 of stack "Work" to "on dragEnter; set the acceptDrop to true; set the cursor to watch; end dragEnter"
open stack "swatches.xtstack.html"
palette stack "Color Swatches"
set the topLeft of stack "Color Swatches" to 960,60
create button "Carry" in card 1 of stack "Color Swatches"
set the rect of button "Carry" of card 1 of stack "Color Swatches" to 100,4,160,24
set the script of button "Carry" of card 1 of stack "Color Swatches" to "on dragStart; set the dragData[private] to 1; end dragStart"
go stack "Work"
choose browse tool
put "set up"`);
    const file = fileURLToPath(url.replace(/#.*/, ""));
    writeFileSync(
      file,
      readFileSync(file, "utf8").replace(
        "<head>",
        `<head><script>
      window.xtNativeApp = { key: "k", menus: "", windows: true, dragImages: ${app} };
      window.drags = [];
      window.ipc = { postMessage(text) {
        let req;
        try { req = JSON.parse(text); } catch { return; }
        if (req.op === "dragImage") drags.push(req);
        if (req.op === "window") queueMicrotask(() => xtNative.reply(req.id, { ok: true, value: {
          x: 0, y: 0, frame: "0,0,0,0", screens: [{ rect: "0,0,1600,1000", working: "0,25,1600,960", scale: 2 }],
        } }));
      } };
      window.opened = [];
      const open = window.open.bind(window);
      window.open = (...args) => { const w = open(...args); opened.push(w); return w; };
    </script>`,
      ),
    );
    const page = await browser.open(url);
    await waitForMessage(page, "set up");
    const win = (title) => `opened.find((w) => !w.closed && w.document.title === ${JSON.stringify(title)})`;
    await page.waitFor(`!!${win("Color Swatches")}?.document.querySelector('[data-name="swatch 30"]')`, { what: "the swatches" });
    await page.waitFor(`!!${win("Work")}?.document.querySelector('[data-name="Own"]')`, { what: "Work's window" });
    await page.eval(`(() => { for (const [w, width, height] of [[${win("Work")}, 400, 300], [${win("Color Swatches")}, 240, 400]]) {
      Object.defineProperty(w, "innerWidth", { value: width });
      Object.defineProperty(w, "innerHeight", { value: height });
    } })()`);
    const seen = JSON.parse(
      await page.eval(`(async () => {
        const w = ${win("Color Swatches")}, work = ${win("Work")};
        const seen = [];
        const wait = (ms) => new Promise((done) => setTimeout(done, ms));
        for (const name of ["Carry", "swatch none"]) {
          const r = w.document.querySelector('[data-name="' + name + '"]').getBoundingClientRect();
          const go = (type, x, y, buttons, on = w) => on.dispatchEvent(new w.PointerEvent(type, { bubbles: true, cancelable: true, view: w, clientX: x, clientY: y, button: type === "pointermove" ? -1 : 0, buttons, pointerId: 1, isPrimary: true }));
          go("pointerdown", r.left + 4, r.top + 4, 1, w.document.querySelector('[data-name="' + name + '"]'));
          await wait(60);
          go("pointermove", r.left + 20, r.top + 4, 1);
          await wait(150);
          // Places on the screen: off every window, a card's button, another.
          for (const [x, y] of [[300, 900], [560, 415], [560, 465]]) {
            go("pointermove", x - 960, y - 60, 1);
            await wait(150);
            const ghost = work.document.querySelector(".xt-drag-ghost");
            seen.push([ghost.style.left, ghost.style.top, ghost.style.visibility, !!ghost.querySelector("img"), ...[w, work].map((o) => o.getComputedStyle(o.document.body).cursor)].join(" "));
          }
          go("pointerup", 560 - 960, 465 - 60, 0);
          await wait(200);
          seen.push([w, work].map((o) => o.document.querySelectorAll(".xt-drag-ghost, [data-drag-cursor]").length).join(" "));
        }
        return JSON.stringify(seen);
      })()`),
    );
    const hidden = app ? "hidden" : "";
    // A swatch's own front script says what takes it, and sets no cursor.
    const expected = (picture, there, own) => [
      `-190px 710px ${hidden} ${picture} not-allowed not-allowed`,
      `70px 225px ${hidden} ${picture} ${there} ${there}`,
      `70px 275px ${hidden} ${picture} ${own} ${own}`,
      "0 0",
    ];
    assert.deepEqual(seen, [...expected(false, "grabbing", "wait"), ...expected(true, "copy", "copy")]);
    const drags = JSON.parse(await page.eval("JSON.stringify(drags)"));
    if (app) {
      const shows = drags.filter((d) => d.phase === "show");
      assert.equal(shows.length, 2);
      for (const { png, width, height } of shows) {
        assert.ok(width >= 10 && height >= 10, `${width} by ${height}`);
        assert.equal(Buffer.from(png, "base64").toString("latin1", 1, 4), "PNG");
      }
      assert.deepEqual([...new Set(drags.filter((d) => d.cursor).map((d) => d.cursor))].sort(), ["copy", "grabbing", "not-allowed", "wait"]);
      assert.equal(drags.at(-1).phase, "end");
    } else assert.equal(drags.length, 0);
    const errors = (await consoleLines(page)).filter((line) => /error/i.test(line));
    assert.deepEqual(errors, []);
  }
});

test("the color swatches keep their colors after a gradient was chosen for the Tools palette", { skip }, async () => {
  // SWL-12: the gradient reached them through the templateGraphic.
  const page = await pageWith(`open stack "tools.xtstack.html"
palette stack "Tools"
set the topLeft of stack "Tools" to 10,440
set the lineSize of the templateGraphic to 6
open stack "swatches.xtstack.html"
palette stack "Color Swatches"
set the topLeft of stack "Color Swatches" to 460,60
create stack "Pal"
set the rect of stack "Pal" to 20,60,240,200
create button "Mine" in card 1 of stack "Pal"
palette stack "Pal"
create stack "Teller"
set the rect of stack "Teller" to 300,60,440,120
create button "Tell" in card 1 of stack "Teller"
set the rect of button "Tell" of card 1 of stack "Teller" to 10,10,100,40
set the script of button "Tell" of card 1 of stack "Teller" to "on mouseUp; put (the fillGradient[type] of the templateGraphic) & slash & (the fillGradient[type] of graphic 1 of stack " & quote & "Color Swatches" & quote & ") & slash & (the lineSize of graphic 1 of stack " & quote & "Color Swatches" & quote & "); end mouseUp"
create button "Pick" in card 1 of stack "Teller"
set the rect of button "Pick" of card 1 of stack "Teller" to 10,42,60,58
set the script of button "Pick" of card 1 of stack "Teller" to "on mouseUp; if the cHow of this stack is empty then set the cHow of this stack to " & quote & "palette" & quote & return & "if the cAgain of this stack is true then" & return & "topLevel stack " & quote & "Pal" & quote & return & "set the cHow of this stack to " & quote & "topLevel" & quote & return & "end if" & return & "set the cAgain of this stack to true" & return & "select button 1 of card 1 of stack " & quote & "Pal" & quote & return & "put the cHow of this stack" & return & "end mouseUp"
create button "Said" in card 1 of stack "Teller"
set the rect of button "Said" of card 1 of stack "Teller" to 70,42,130,58
set the script of button "Said" of card 1 of stack "Teller" to "on mouseUp; put the cHow of this stack && (the backColor of button 1 of card 1 of stack " & quote & "Pal" & quote & " is not empty); end mouseUp"
hide message box
put "ready"`);
  await waitForMessage(page, "ready");
  const tab = (text) => page.click({ selector: '[data-name="Kind"] [role=tab], [data-name="Kind"] button', text });
  await tab("Gradients");
  await page.waitFor(`!!document.querySelector('[data-name="gradient 6"]')`, { what: "the gradients" });
  await page.click('[data-name="gradient 6"]');
  await tab("Colors");
  await page.waitFor(`!!document.querySelector('[data-name="swatch 30"]')`, { what: "the colors again" });
  await page.click('[data-name="Tell"]');
  // The Tools palette has it; the swatches don't.
  await waitForMessage(page, "linear//1");
  // SWL-13: a palette's selected object takes no color; a topLevel stack's does.
  const chosen = async (how, answer) => {
    await page.click('[data-name="Pick"]');
    await waitForMessage(page, how);
    await page.click('[data-name="swatch 30"]');
    await page.click('[data-name="Said"]');
    await waitForMessage(page, answer);
  };
  await chosen("palette", "palette false");
  await chosen("topLevel", "topLevel true");
});

test("No Color is the first swatch of each list, and the Text Palette's alignment buttons show icons", { skip }, async () => {
  // SWL-11, BTN-24.
  const page = await pageWith(`create stack "Work"
set the rect of stack "Work" to 60,300,400,460
create button "B" in card 1 of stack "Work"
set the rect of button "B" of card 1 of stack "Work" to 20,20,160,60
set the backColor of button "B" of card 1 of stack "Work" to "10,20,30"
xtShowPalette "text", "TextPalette"
set the topLeft of stack "TextPalette" to 10,40
open stack "swatches.xtstack.html"
palette stack "Color Swatches"
set the topLeft of stack "Color Swatches" to 460,190
select button "B" of card 1 of stack "Work"
hide message box
put "ready"`);
  await waitForMessage(page, "ready");
  await page.waitFor(`document.querySelector('[data-name="tpGravMenu"]')`, { what: "the icon's place" });
  if (process.env.XT_SHOT) {
    const { data } = await page.send("Page.captureScreenshot", { format: "png" });
    writeFileSync(`${process.env.XT_SHOT}-text-swatches.png`, Buffer.from(data, "base64"));
  }
  assert.equal(await page.eval(`["tpAlignL", "tpAlignC", "tpAlignR", "tpStrike"].map((n) => document.querySelector('[data-name="' + n + '"]').textContent.trim()).join("")`), "");
  await page.click('[data-name="tpIcoAlignR"]');
  await page.waitFor(`getComputedStyle(document.querySelector('[data-name="B"]')).textAlign === "right"`, { what: "the button's text at the right" });
  const first = (prefix) =>
    page.eval(`(() => {
      const all = [...document.querySelectorAll('[data-name^="${prefix} "], [data-name="swatch none"]')].map((e) => ({ name: e.dataset.name, r: e.getBoundingClientRect() }));
      all.sort((a, b) => a.r.top - b.r.top || a.r.left - b.r.left);
      return all[0].name + (all[0].r.width === all[1].r.width && all[0].r.top === all[1].r.top && all[0].r.right <= all[1].r.left);
    })()`);
  assert.equal(await first("swatch"), "swatch nonetrue");
  await page.click('[data-name="swatch none"]');
  await page.waitFor(`getComputedStyle(document.querySelector('[data-name="B"]')).backgroundColor !== "rgb(10, 20, 30)"`, { what: "the color gone" });
  await page.click({ selector: '[data-name="Kind"] [role=tab], [data-name="Kind"] button', text: "Gradients" });
  await page.waitFor(`!!document.querySelector('[data-name="gradient 1"]')`, { what: "the gradients" });
  assert.equal(await first("gradient"), "swatch nonetrue");
  if (process.env.XT_SHOT) {
    const { data } = await page.send("Page.captureScreenshot", { format: "png" });
    writeFileSync(`${process.env.XT_SHOT}-gradients.png`, Buffer.from(data, "base64"));
  }
});

test("the arrow keys in a palette's list stay in the palette", { skip }, async () => {
  // LFD-7: the front stack heard them too, and turned its cards.
  const page = await pageWith(`create stack "Front"
set the rect of stack "Front" to 420,60,700,260
create card in stack "Front"
set the script of stack "Front" to "on arrowKey k; global gHeard; put k & space after gHeard; end arrowKey" & return & "on rawKeyDown k; global gHeard; put raw & space after gHeard; pass rawKeyDown; end rawKeyDown" & return & "on keyDown k; global gHeard; put k & space after gHeard; end keyDown"
create stack "Lists"
set the rect of stack "Lists" to 40,60,300,260
create field "L" in card 1 of stack "Lists"
set the rect of field "L" of card 1 of stack "Lists" to 10,10,200,150
put "one" & return & "two" & return & "three" & return & "four" into field "L" of card 1 of stack "Lists"
set the listBehavior of field "L" of card 1 of stack "Lists" to true
set the script of stack "Lists" to "on arrowKey k; global gOwn; put k & space after gOwn; if the hilitedLine of field 1 of card 1 of stack id" && the id of stack "Lists" && "is not 3 then pass arrowKey; end arrowKey" & return & "on keyDown k; global gOwn; put k & space after gOwn; end keyDown"
palette stack "Lists"
go stack "Front"
create button "Tell" in card 1 of stack "Lists"
set the rect of button "Tell" of card 1 of stack "Lists" to 10,160,100,190
set the script of button "Tell" of card 1 of stack "Lists" to "on mouseUp; global gHeard, gOwn; put the hilitedLine of field 1 of the owner of me && gOwn & slash & gHeard; end mouseUp"
put "ready"`);
  await waitForMessage(page, "ready");
  await page.click({ selector: '[data-name="L"] .xt-list-row', text: "one" });
  const line = (n) => page.waitFor(`document.querySelector('[data-name="L"] .xt-hilited')?.dataset.line === "${n}"`, { what: `line ${n} chosen` });
  await line(1);
  await page.key("ArrowDown");
  await line(2);
  await page.key("ArrowDown");
  await line(3);
  // Its own handler keeps this one, and the choice stays.
  await page.key("ArrowDown");
  await page.key("ArrowRight");
  await page.send("Input.dispatchKeyEvent", { type: "keyDown", key: "x", code: "KeyX", text: "x", windowsVirtualKeyCode: 88 });
  await page.click('[data-name="Tell"]');
  await waitForMessage(page, "3 down down down right x /");
});

test("a key goes to the control with the focus and up its path, unless its traversalOn is false", { skip }, async () => {
  // KEY-15, FOC-1.
  const page = await pageWith(`create stack "Front"
set the rect of stack "Front" to 420,60,700,260
set the script of stack "Front" to "on arrowKey k; put front && k; end arrowKey"
create stack "Pal"
set the rect of stack "Pal" to 40,60,300,330
create scrollbar "S" in card 1 of stack "Pal"
set the rect of scrollbar "S" of card 1 of stack "Pal" to 10,10,200,30
create field "Locked" in card 1 of stack "Pal"
set the rect of field "Locked" of card 1 of stack "Pal" to 10,40,200,80
put "some words" into field "Locked" of card 1 of stack "Pal"
set the lockText of field "Locked" of card 1 of stack "Pal" to true
create button "B" in card 1 of stack "Pal"
set the rect of button "B" of card 1 of stack "Pal" to 10,90,100,115
create field "List" in card 1 of stack "Pal"
set the rect of field "List" of card 1 of stack "Pal" to 10,120,200,200
put "one" & return & "two" into field "List" of card 1 of stack "Pal"
set the listBehavior of field "List" of card 1 of stack "Pal" to true
set the traversalOn of field "List" of card 1 of stack "Pal" to false
set the script of scrollbar "S" of card 1 of stack "Pal" to "on arrowKey k; put own && k; end arrowKey"
set the script of stack "Pal" to "on arrowKey k; put the short name of the target && k; end arrowKey"
palette stack "Pal"
go stack "Front"
put "ready"`);
  await waitForMessage(page, "ready");
  const focus = (name) => page.eval(`(() => { const p = document.querySelector('[data-name="${name}"]'); (p.matches("input, textarea, button, [tabindex]") ? p : p.querySelector("input, textarea, button")).focus({ focusVisible: true }); return 0; })()`);
  await focus("S");
  await page.key("ArrowRight");
  await waitForMessage(page, "own right");
  await focus("Locked");
  await page.key("ArrowDown");
  await waitForMessage(page, "Locked down");
  await focus("B");
  await page.key("ArrowUp");
  await waitForMessage(page, "B up");
  await page.click({ selector: '[data-name="List"] .xt-list-row', text: "one" });
  await page.key("ArrowLeft");
  await waitForMessage(page, "front left");
  // A button pressed with the mouse doesn't take the keys, as on a Mac.
  await page.click('[data-name="B"]');
  await page.key("ArrowRight");
  await waitForMessage(page, "front right");
});

test("the Unicode Glyph Browser turns pages, and a click on a character copies it and types it", { skip }, async () => {
  // IDE-28: it goes where the insertion point was, in another stack.
  const page = await pageWith(`create field "F"
set the rect of field "F" to 20,20,220,60
put "ab" into field "F"
create field "Locked"
put "no" into field "Locked"
set the lockText of field "Locked" to true
put the long id of field "F" into gF
xtShowPalette "unicode", "Unicode Glyph Browser"
set the topLeft of stack "Unicode Glyph Browser" to 500,30
hide message box
create button "Tell" of card 1 of stack id 1
set the rect of button "Tell" of card 1 of stack id 1 to 20,100,120,124
set the script of button "Tell" of card 1 of stack id 1 to "on mouseUp; put field 1 && the clipboardData[" & quote & "text" & quote & "] && field " & quote & "Range" & quote & " of card 1 of stack " & quote & "Unicode Glyph Browser" & quote & "; end mouseUp"
dispatch "ubShowBlock" to card 1 of stack "Unicode Glyph Browser" with "0 - 127; Basic Latin"
select after char 1 of gF`);
  const glyph = (text) => page.click({ selector: '[data-name="Glyphs"] [data-link]', text });
  await glyph("&");
  await glyph("Z");
  await page.click('[data-name="Tell"]');
  await waitForMessage(page, "a&Zb Z 33 - 127");
  await page.eval(`xtUi.puts.length = 0`);
  await page.click('[data-name="Block"]');
  await page.eval(`[...document.querySelectorAll(".xt-menu-item")].find((e) => /; Cyrillic$/.test(e.textContent)).scrollIntoView({ block: "center" })`);
  await page.click({ selector: ".xt-menu-item", text: "1024 - 1279; Cyrillic" });
  await page.waitFor(`document.querySelector('[data-name="Range"]').textContent.includes("1024 - 1151") || document.querySelector('[data-name="Range"]').value === "1024 - 1151"`, { what: "the block" });
  await page.click('[data-name="Next"]');
  await page.waitFor(`[...document.querySelectorAll('[data-name="Glyphs"] [data-link]')][0]?.dataset.link === "1152"`, { what: "the next page" });
  if (process.env.XT_SHOT) {
    const { data } = await page.send("Page.captureScreenshot", { format: "png" });
    writeFileSync(`${process.env.XT_SHOT}-unicode.png`, Buffer.from(data, "base64"));
  }
  assert.equal(await page.eval(`document.querySelector('[data-name="Next"]').disabled`), true);
  const errors = (await consoleLines(page)).filter((line) => /error/i.test(line));
  assert.deepEqual(errors, []);
});

test("in mouseUp the mouse is up, for a button, an icon, a field, and a list", { skip }, async () => {
  // EVT-28: found in the maintainer's Unicode Glyph Browser, whose loops
  // stop if the mouse is down.
  const page = await pageWith(`create button "Button"
create svgIcon "Icon"
create field "Field"
set the lockText of field "Field" to true
create field "List"
put "a" & return & "b" into field "List"
set the lockText of field "List" to true
set the listBehavior of field "List" to true
put 10 into tTop
repeat for each item tName in "Button,Icon,Field,List"
  set the rect of control tName to 20, tTop, 120, tTop + 40
  set the script of control tName to "on mouseDown; put the short name of me && the mouse; end mouseDown" & return & "on mouseUp; put the short name of me && the mouse; end mouseUp"
  add 50 to tTop
end repeat
put the text of field "Field"`);
  for (const name of ["Button", "Icon", "Field", "List"]) {
    await page.click(`[data-name="${name}"]`);
    await page.waitFor(`xtUi.puts.length >= ${{ Button: 3, Icon: 5, Field: 7, List: 9 }[name]}`, { what: `${name}'s mouseUp` });
  }
  const said = (await messages(page)).slice(1);
  assert.deepEqual(said, ["Button", "Icon", "Field", "List"].flatMap((name) => [`${name} down`, `${name} up`]));
});

test("a stack built as a standalone opens by itself and runs", { skip }, async () => {
  // R7, 5.18: tools/standalone.mjs's page with one stack, opened from disk.
  const { XtEngine } = await import("../crates/xt-wasm/js/xt.mjs");
  const { buildPage, engineBytes } = await import("../tools/bundler.mjs");
  const engine = await XtEngine.instantiate(await engineBytes());
  let stackText = "";
  await engine.runScript(
    `create stack "Hello App"
set the rect of this stack to "60,60,380,220"
create button "Greet"
set the rect of button "Greet" to "20,20,160,48"
set the script of button "Greet" to "on mouseUp" & return & "put " & quote & "clicked" & quote & " into field 1" & return & "end mouseUp"
create field "Out"
set the rect of field "Out" to "20,60,300,120"
save this stack as "hello.xtstack.html"`,
    { save: async (req) => (stackText = req.text) },
  );
  const html = await buildPage("web/player.html", { XT_STACK_NAME: "hello.xtstack.html", XT_STACK_TEXT: stackText });
  const file = join(dir, "Hello.html");
  writeFileSync(file, html);
  const page = await browser.open(pathToFileURL(file).href);
  await page.waitFor(`document.title === "Hello App"`, { what: "the stack to open", timeout: 10000 });
  assert.equal(await page.eval(`document.querySelectorAll(".xt-window").length`), 1, "only the stack's window");
  await page.click(".xt-button");
  await page.waitFor(`document.querySelector("textarea.xt-field")?.value === "clicked"`, { what: "the button's script" });
  assert.equal(await page.eval(`document.getElementById("problem").hidden`), true);
});

test("the backdrop covers the screen behind every window and hears clicks", { skip }, async () => {
  // BDR-1: a borderless layer under the windows; a click goes to the card.
  const page = await pageWith(`set the script of this card to "on mouseUpInBackdrop" & return & "put" && quote & "backdrop clicked" & quote & return & "end mouseUpInBackdrop"
set the backdrop to "red"
set the hideBackdrop to true
put "ready"`);
  await page.waitFor(`!!document.querySelector(".xt-backdrop")`, { what: "the backdrop" });
  const look = await page.eval(`(() => {
    const b = document.querySelector(".xt-backdrop");
    const w = document.querySelector(".xt-window");
    const s = getComputedStyle(b);
    return { color: s.backgroundColor, below: Number(s.zIndex) < Number(getComputedStyle(w).zIndex) };
  })()`);
  assert.equal(look.color, "rgb(255, 0, 0)");
  assert.ok(look.below, "under the windows");
  // A corner of the screen, away from the stack's window.
  await page.eval(`(() => {
    const b = document.querySelector(".xt-backdrop");
    const r = b.getBoundingClientRect();
    for (const type of ["mousedown", "mouseup"]) {
      b.dispatchEvent(new MouseEvent(type, { bubbles: true, clientX: r.right - 2, clientY: r.bottom - 2 }));
    }
  })()`);
  await page.waitFor(`(window.xtUi?.puts ?? []).includes("backdrop clicked")`, { what: "mouseUpInBackdrop" });
  // BDR-2: with the hideBackdrop, it is hidden while another program is in
  // front, and back when the page is.
  assert.equal(await page.eval(`document.querySelector(".xt-backdrop").dataset.hide`), "true");
  await page.eval(`window.dispatchEvent(new Event("blur"))`);
  assert.equal(await page.eval(`getComputedStyle(document.querySelector(".xt-backdrop")).display`), "none");
  await page.eval(`window.dispatchEvent(new Event("focus"))`);
  assert.equal(await page.eval(`getComputedStyle(document.querySelector(".xt-backdrop")).display`), "block");
});

test("a click on a list field's line chooses it and sends mouseUp (LFD-4)", { skip }, async () => {
  const page = await pageWith(`create field "L"
put "one" & return & "two" & return & "three" into field "L"
set the lockText of field "L" to true
set the listBehavior of field "L" to true
set the script of field "L" to "on mouseUp" & return & "put the hilitedLine of me && the selectedText of me" & return & "end mouseUp"
put "ready"`);
  await page.waitFor(`!!document.querySelector(".xt-list-row[data-line='2']")`, { what: "the list's rows" });
  await page.eval(`(() => {
    const row = document.querySelector(".xt-list-row[data-line='2']");
    const r = row.getBoundingClientRect();
    for (const type of ["pointerdown", "pointerup"]) {
      row.dispatchEvent(new PointerEvent(type, { bubbles: true, button: 0, clientX: r.left + 4, clientY: r.top + 4 }));
    }
  })()`);
  await page.waitFor(`(window.xtUi?.puts ?? []).includes("2 two")`, { what: "mouseUp with the chosen line" });
  await page.waitFor(`document.querySelector(".xt-list-row[data-line='2']")?.classList.contains("xt-hilited")`, {
    what: "the chosen line hilited",
  });
});

test("measureText measures text alone in a control's font", { skip }, async () => {
  // MSR-2: wider text and a bigger font need more; no margins are counted.
  const page = await pageWith(`create button "B"
set the textSize of button "B" to 12
put measureText("Mm", button "B") into a
put measureText("MmMmMmMm", button "B") into b
set the textSize of button "B" to 24
put measureText("Mm", button "B") into c
put item 2 of measureText("Mm", button "B", "size") into h
put a && b && c && h`);
  const shown = (await messages(page)).at(-1) ?? "";
  const [a, b, c, h] = shown.split(" ").map(Number);
  const say = `sizes ${shown}`;
  assert.ok(a > 8 && a < 40, `two letters at 12: ${say}`);
  assert.ok(b > a * 3, `eight letters: ${say}`);
  assert.ok(c > a * 1.5, `the bigger font: ${say}`);
  assert.ok(h > 20 && h < 50, `one line at 24: ${say}`);
});

test("the card's surface selects no text, and a click on it is the card's", { skip }, async () => {
  // EVT-13: dragging over the card selects nothing but a field's text; a
  // click on anything of the card's that isn't a part reaches the card.
  const page = await pageWith(`create button "B"
create field "F"
set the script of this card to "on mouseUp" & return & "put the name of the target" & return & "end mouseUp"
put "set up"`);
  await waitForMessage(page, "set up");
  const style = (sel) => `getComputedStyle(document.querySelector(${JSON.stringify(sel)})).userSelect`;
  assert.equal(await page.eval(style(".xt-top .xt-card")), "none");
  assert.equal(await page.eval(style(".xt-top .xt-button")), "none");
  assert.equal(await page.eval(style(".xt-top .xt-field")), "text");
  await page.eval(`(() => {
    const extra = document.createElement("div");
    document.querySelector(".xt-top .xt-card").append(extra);
    extra.dispatchEvent(new MouseEvent("click", { bubbles: true }));
  })()`);
  await page.waitFor(`xtUi.puts.some((m) => m.startsWith("card id"))`, { what: "the card's mouseUp" });
  // A card never takes the keyboard focus (no traversalOn, as in OXT).
  assert.equal(await page.eval(`document.querySelector(".xt-top .xt-card").tabIndex`), -1);
});

test("the page honors buttons' and fields' control properties", { skip }, async () => {
  // FOC-1, FOC-2, BTN-11, BTN-12, FLP-2, FLP-4, FLP-1, FLP-3.
  const page = await pageWith(`create button "Skip"
set the traversalOn of button "Skip" to false
set the showFocusBorder of button "Skip" to false
create button "A"
set the rect of button "A" to 10,40,80,60
set the family of button "A" to 1
create button "B"
set the rect of button "B" to 10,70,80,90
set the family of button "B" to 1
set the hilite of button "B" to true
create button "Key"
set the rect of button "Key" to 100,40,180,60
set the accelKey of button "Key" to "k"
set the script of button "Key" to "on mouseUp" & return & "put " & quote & "key clicked" & quote & return & "end mouseUp"
create field "Ruled"
set the rect of field "Ruled" to 10,100,200,160
set the showLines of field "Ruled" to true
set the textDirection of field "Ruled" to "rtl"
set the vScrollbar of field "Ruled" to true
set the scrollbarWidth of field "Ruled" to 14
set the autoTab of field "Ruled" to true
put "one" into field "Ruled"
create field "Next"
set the rect of field "Next" to 10,170,200,200
put "set up"`);
  await waitForMessage(page, "set up");
  const el = (name) => `document.querySelector('.xt-top [data-name="${name}"]')`;
  assert.equal(await page.eval(`${el("Skip")}.tabIndex`), -1);
  assert.equal(await page.eval(`${el("Skip")}.classList.contains("xt-no-focus-ring")`), true);
  // A click on A hilites it; the engine turns B off.
  await page.eval(`${el("A")}.click()`);
  await page.waitFor(`${el("A")}?.classList.contains("xt-hilite") && !${el("B")}?.classList.contains("xt-hilite")`, { what: "A on, B off" });
  // The k key clicks Key.
  await page.eval(`document.dispatchEvent(new KeyboardEvent("keydown", { key: "k", bubbles: true }))`);
  await waitForMessage(page, "key clicked");
  const ruled = el("Ruled");
  assert.equal(await page.eval(`${ruled}.classList.contains("xt-showlines") && ${ruled}.dir === "rtl"`), true);
  assert.equal(await page.eval(`${ruled}.style.getPropertyValue("--xt-sbw")`), "14px");
  // Return types a line while there is room for one to be seen; on the
  // last visible line it goes on to the next field.
  await page.eval(`${ruled}.focus()`);
  await page.eval(`${ruled}.setSelectionRange(3, 3)`);
  await page.key("Enter");
  await page.waitFor(`${ruled}.value === "one\\n"`, { what: "a second line" });
  await page.eval(`(() => { const f = ${ruled}; f.value = "one\\ntwo\\nthree\\nfour\\nfive"; f.scrollTop = 0; f.focus(); })()`);
  await page.eval(`(() => { const f = ${ruled}; f.focus(); f.setSelectionRange(24, 24); f.scrollTop = f.scrollHeight; f.dispatchEvent(new KeyboardEvent("keydown", { key: "Enter", bubbles: true, cancelable: true })); })()`);
  assert.equal(await page.eval(`document.activeElement === ${el("Next")}`), true);
});

test("the Inspector sets a value on every selected object, with the Pointer tool chosen", { skip }, async () => {
  // IDE-5, IDE-23: a row a property, in a scrolling group; a field's value
  // is typed, a true-or-false one is a checkbox clicked.
  const page = await pageWith(`create button "B"
set the rect of button "B" to 20,200,100,230
create field "F"
set the rect of field "F" to 120,200,220,260
choose pointer tool
select button "B" and field "F"
xtShowInspector
put "set up"`);
  await waitForMessage(page, "set up");
  const rect = '[data-name="v3"]';
  await page.waitFor(`document.querySelector('${rect}')?.value === "(mixed)" || document.querySelector('${rect}')?.textContent === "(mixed)"`, { what: "the rect row" });
  await page.click(rect);
  await page.eval(`document.execCommand("selectAll")`);
  await page.type("30,40,90,70");
  await page.key("Enter");
  await page.waitFor(`document.querySelector('[data-name="B"]').getBoundingClientRect().width === 60`, { what: "the rect set on both" });
  // A checkbox: no typing.
  const visible = await page.eval(`(() => { const n = [...document.querySelectorAll('[data-name^="n"]')].find((f) => (f.value ?? f.textContent).trim() === "visible"); return n && n.dataset.name.slice(1); })()`);
  assert.ok(visible, "a visible row");
  await page.click(`[data-name="v${visible}"]`);
  await page.waitFor(`!document.querySelector('[data-name="B"]') || getComputedStyle(document.querySelector('[data-name="B"]')).display === "none" || document.querySelector('[data-name="B"]').hidden`, { what: "both hidden by the checkbox" });
});

test("one click on a button in a window behind both presses it and brings the window forward", { skip }, async () => {
  // WIN-42: the window comes forward after the press, so the press isn't
  // lost to the redraw that brings it forward (palette buttons were slow).
  const page = await pageWith(`create stack "Back"
set the rect of stack "Back" to 40,80,240,200
create button "Go" in card 1 of stack "Back"
set the rect of button "Go" of stack "Back" to 20,20,120,44
set the script of button "Go" of stack "Back" to "on mouseUp; put " & quote & "pressed" & quote & "; end mouseUp"
go stack "Back"
create stack "Front"
set the rect of stack "Front" to 300,80,500,200
go stack "Front"
hide message box
put "set up"`);
  await waitForMessage(page, "set up");
  await page.click('[data-name="Go"]');
  await waitForMessage(page, "pressed");
  const front = `document.querySelector(".xt-window.xt-top .xt-title")?.textContent`;
  await page.waitFor(`${front} === "Back"`, { what: "the window brought forward" });
});

test("the Script Editor: typing, Apply, tabs, and the window's title", { skip }, async () => {
  // IDE-6, IDE-7.
  const page = await pageWith(`create button "Go"
set the script of button "Go" to "-- old"
edit the script of button "Go"
edit the script of this card
put "set up"`);
  await waitForMessage(page, "set up");
  const field = `document.querySelector('[data-name="Script"]')`;
  const tab = (n) => `document.querySelectorAll('[data-name="Tabs"] .xt-tab')[${n}]`;
  await page.waitFor(`${tab(1)}?.getAttribute("aria-selected") === "true"`, { what: "two tabs, the card's shown" });
  await page.click({ selector: '[data-name="Tabs"] .xt-tab', text: 'button "Go"' });
  const text = `(${field}.value ?? ${field}.innerText)`;
  await page.waitFor(`${text}.includes("-- old")`, { what: "the button's script" });
  assert.match(await page.eval(`getComputedStyle(${field}).fontFamily`), /Menlo|mono/i);
  await page.click('[data-name="Script"]');
  await page.eval(`document.execCommand("selectAll")`);
  await page.type("on mouseUp");
  await page.click('[data-name="Apply"]');
  const status = `document.querySelector('[data-name="Status"]').textContent + (document.querySelector('[data-name="Status"]').value ?? "")`;
  await page.waitFor(`(${status}).includes("The script has an error")`, { what: "the error" });
  await page.click('[data-name="Script"]');
  await page.eval(`document.execCommand("selectAll")`);
  await page.type("-- new");
  await page.click('[data-name="Apply"]');
  await page.waitFor(`(${status}).includes("Applied.")`, { what: "the script applied" });
  const titles = await page.eval(`[...document.querySelectorAll(".xt-title")].map((t) => t.textContent)`);
  assert.ok(titles.includes('Script of button "Go"'), titles.join());
  if (process.env.XT_SHOT) {
    const { data } = await page.send("Page.captureScreenshot", { format: "png" });
    writeFileSync(process.env.XT_SHOT, Buffer.from(data, "base64"));
  }
});

test("scripts are colored as they are typed, exactly over the field's text", { skip }, async () => {
  // IDE-8.
  const page = await pageWith(`create button "Go"
set the script of button "Go" to "on mouseUp" & return & "  put 1 into x -- one" & return & return & "end mouseUp"
edit the script of button "Go"
put "set up"`);
  await waitForMessage(page, "set up");
  const field = `document.querySelector('[data-name="Script"]')`;
  const layer = `${field}.nextElementSibling`;
  const rows = `[...${layer}.firstChild.children].map((r) => r.textContent.replace("\\u200b", ""))`;
  await page.waitFor(`${layer}?.className === "xt-script-layer"`, { what: "the colored layer" });
  assert.deepEqual(await page.eval(rows), ["on mouseUp", "  put 1 into x -- one", "", "end mouseUp"]);
  const color = (kind) => page.eval(`getComputedStyle(${layer}.querySelector(".xt-word-${kind}")).color`);
  assert.equal(await color("keyword"), "rgb(122, 31, 162)");
  assert.equal(await color("comment"), "rgb(102, 102, 110)");
  // Typing goes into the field, and its colors follow.
  await page.click('[data-name="Script"]');
  await page.eval(`${field}.setSelectionRange(10, 10)`);
  await page.type(" pKey");
  await page.key("Enter");
  await page.type("beep");
  await page.waitFor(`${layer}.querySelectorAll(".xt-word-command").length === 2`, { what: "the new line colored" });
  assert.equal(await page.eval(`${field}.value`), "on mouseUp pKey\nbeep\n  put 1 into x -- one\n\nend mouseUp");
  assert.equal(await page.eval(`${rows}.join("\\n")`), await page.eval(`${field}.value`));
  // Undo is still the browser's own.
  await page.eval(`document.execCommand("undo")`);
  assert.ok(!(await page.eval(`${field}.value`)).includes("beep"));
  // Long enough to scroll both ways: the layer's text is as large as the
  // field's, and moves with it.
  await page.eval(`(() => { const f = ${field}; f.value = Array.from({ length: 200 }, (_, i) => "put " + "x".repeat(i) + " into y" + i).join("\\n"); f.dispatchEvent(new Event("input", { bubbles: true })); f.scrollTop = 500; f.scrollLeft = 120; })()`);
  await page.waitFor(`${layer}.firstChild.style.transform.includes("-120px")`, { what: "the layer to scroll" });
  const sizes = await page.eval(`[${field}.scrollWidth, ${layer}.firstChild.scrollWidth, ${field}.scrollHeight, ${layer}.firstChild.offsetHeight]`);
  assert.ok(Math.abs(sizes[0] - sizes[1]) <= 4 && Math.abs(sizes[2] - sizes[3]) <= 2, `sizes ${sizes}`);
});

test("a script editor that is open takes a new scriptTextFont and scriptTextSize", { skip }, async () => {
  // IDE-7, IDE-8: the field and its colored layer change together, and
  // there is still one layer, lying exactly over the field's text.
  const page = await pageWith(`create button "Go"
set the script of button "Go" to "on mouseUp" & return & "  beep" & return & "end mouseUp"
create button "Bigger"
set the rect of button "Bigger" to "200,10,300,40"
set the script of button "Bigger" to "on mouseUp" & return & "set the scriptTextSize to 23" & return & "set the scriptTextFont to " & quote & "Courier" & quote & return & "put " & quote & "changed" & quote & return & "end mouseUp"
edit the script of button "Go"
send "mouseUp" to button "Bigger" in 800 milliseconds
put "set up"`);
  await waitForMessage(page, "set up");
  const field = `document.querySelector('[data-name="Script"]')`;
  const layer = `${field}.nextElementSibling`;
  await page.waitFor(`${layer}?.className === "xt-script-layer"`, { what: "the colored layer" });
  const look = () =>
    page.eval(`[getComputedStyle(${field}).fontSize, getComputedStyle(${layer}.firstChild).fontSize, getComputedStyle(${field}).fontFamily, getComputedStyle(${layer}.firstChild).fontFamily, document.querySelectorAll(".xt-script-layer").length, getComputedStyle(${field}).lineHeight, getComputedStyle(${layer}.firstChild).lineHeight, ${field}.scrollHeight, ${layer}.firstChild.offsetHeight]`);
  await waitForMessage(page, "changed");
  await page.waitFor(`getComputedStyle(${field}).fontSize === "23px"`, { what: "the field's new size" });
  const [fieldSize, layerSize, fieldFont, layerFont, , fieldLine, layerLine] = await look();
  assert.equal(layerSize, fieldSize);
  assert.equal(layerFont, fieldFont);
  assert.equal(layerLine, fieldLine);
  // One layer for the editor's field (the Message Box's fields have theirs).
  assert.equal(await page.eval(`document.querySelectorAll(".xt-script-layer[data-for='" + ${field}.dataset.ref + "']").length`), 1);
});

test("a script field's quotes stay plain", { skip }, async () => {
  // IDE-17: curly quotes typed into a script become plain ones; a field
  // that doesn't color scripts keeps them.
  const page = await pageWith(`create button "Go"
set the script of button "Go" to "on mouseUp" & return & "end mouseUp"
create field "Notes"
edit the script of button "Go"
put "set up"`);
  await waitForMessage(page, "set up");
  await page.waitFor(`!!document.querySelector('[data-name="Script"]')`, { what: "the Script Editor" });
  await page.click('[data-name="Script"]');
  await page.type("put \u201Chi\u201D \u2018x\u2019");
  await page.waitFor(`document.querySelector('[data-name="Script"]').value.includes('put "hi" \\'x\\'')`, { what: "plain quotes" });
  assert.equal(await page.eval(`document.querySelector('[data-name="Script"]').spellcheck`), false);
  assert.equal(await page.eval(`document.querySelector('[data-name="Notes"]').spellcheck`), true);
});

test("SVG icon families load from the files beside the page", { skip }, async () => {
  // SVI-3: the page fetches icons/*.tsv when a family is loaded.
  const page = await pageWith(`loadOXTIcons
put the result & "|" & iconFamilies() & "|" & (the number of lines of iconNamesForFamily("OXTide") > 50)
create svgIcon "G"
set the iconPresetName of svgIcon "G" to "OXTide/Airbrush"
put char 1 to 4 of the iconPath of svgIcon "G"`);
  await waitForMessage(page, "|OXTide|true");
  await waitForMessage(page, "M136");
});

test("a new svgIcon is a star, and OXTide is the icon family from the start", { skip }, async () => {
  // SVI-5 (maintainer, 2026-12-20): nothing was loaded by the script.
  const page = await pageWith(`create svgIcon "New"
put the iconPresetName of svgIcon "New" into tName
put the iconPath of svgIcon "New" into tPath
put getCurrentIconFamily() && tName && (iconSVGPathFromName("Star") is tPath) && iconFamilies()
create svgIcon "G"
set the iconPresetName of svgIcon "G" to "Airbrush"
put "found" && char 1 to 4 of the iconPath of svgIcon "G"
create svgIcon "Own"
set the iconPath of svgIcon "Own" to "M0 0 L10 10"
put "own [" & the iconPresetName of svgIcon "Own" & "]"
`);
  await waitForMessage(page, "OXTide Star true OXTide");
  await waitForMessage(page, "found M136");
  await waitForMessage(page, "own []");
  await page.waitFor(`document.querySelector('.xt-top [data-name="New"] .xt-shape path')?.getAttribute("d").startsWith("M12")`, { what: "the star" });
});

test("a scriptTextSize typed in the Message Box reaches every colored field", { skip }, async () => {
  // IDE-7, IDE-8: as a person does it, with the Message Box's own field
  // focused while it changes.
  const page = await pageWith(`create button "Go"
set the script of button "Go" to "on mouseUp" & return & "  beep" & return & "end mouseUp"
edit the script of button "Go"
put "set up"`);
  await waitForMessage(page, "set up");
  const command = `[...document.querySelectorAll("textarea")].find((t) => t.closest(".xt-window")?.textContent.includes("") && t.dataset.name === "Command")`;
  await page.waitFor(`!!${command}`, { what: "the Message Box" });
  await page.click('[data-name="Command"]');
  await page.type("set the scriptTextSize to 23");
  await page.key("Enter");
  await page.waitFor(`getComputedStyle(document.querySelector('[data-name="Script"]')).fontSize === "23px"`, { what: "the editor's new size" });
  await new Promise((r) => setTimeout(r, 300));
  const pairs = await page.eval(`[...document.querySelectorAll(".xt-script-layer")].filter((l) => !l.hidden).map((l) => {
    const f = l.previousElementSibling;
    return [f?.dataset.name, getComputedStyle(f).fontSize, getComputedStyle(l.firstChild).fontSize, l.isConnected && f?.isConnected];
  })`);
  for (const [name, field, layer] of pairs) assert.equal(layer, field, `${name}: ${JSON.stringify(pairs)}`);
  // IDE-8: selected text is see-through too, in `color` as well, which is
  // what Firefox draws it in (seen in Firefox 162, 2026-12-19).
  assert.equal(await page.eval(`getComputedStyle(document.querySelector('[data-name="Script"]'), "::selection").color`), "rgba(0, 0, 0, 0)");
});

test("typed keys can be undone, and a script's colors follow each one", { skip }, async () => {
  // KEY-1, IDE-8: with real key presses, which the page types itself.
  const page = await pageWith(`create button "Go"
edit the script of button "Go"
put "set up"`);
  await waitForMessage(page, "set up");
  const field = `document.querySelector('[data-name="Script"]')`;
  const value = () => page.eval(`${field}.value`);
  await page.click('[data-name="Script"]');
  await page.press("beep 2\nput 34");
  await page.waitFor(`${field}.value === "beep 2\\nput 34"`, { what: "the typed text" });
  assert.equal(await page.eval(`[...${field}.nextElementSibling.firstChild.children].map((r) => r.textContent).join("\\n")`), await value());
  assert.equal(await page.eval(`[...${field}.nextElementSibling.querySelectorAll(".xt-word-number")].at(-1).textContent`), "34");
  await page.eval(`document.execCommand("undo")`);
  assert.notEqual(await value(), "beep 2\nput 34");
  for (let i = 0; i < 20 && (await value()) !== ""; i++) await page.eval(`document.execCommand("undo")`);
  assert.equal(await value(), "");
  // The engine has what the field has.
  await page.press("x");
  await page.waitFor(`${field}.value === "x"`, { what: "the x" });
});

test("the Script Editor lists the handlers as they are typed, and typing can still be undone", { skip }, async () => {
  // IDE-11, KEY-11: the list is drawn again alone, so the field stays.
  const lines = ["on mouseUp", ...Array(40).fill("  beep"), "end mouseUp", "", "on mouseDown", "end mouseDown"].join('" & return & "');
  const page = await pageWith(`create button "Go"
set the script of button "Go" to "${lines}"
edit the script of button "Go"
hide message box
put "set up"`);
  await waitForMessage(page, "set up");
  const field = `document.querySelector('[data-name="Script"]')`;
  const rows = `[...document.querySelectorAll('[data-name="Handlers"] .xt-list-row')].map((r) => r.textContent.replace("\u200b", "")).join()`;
  const chosen = `document.querySelector('[data-name="Handlers"] .xt-list-row[aria-selected=true]')?.textContent.replace("\u200b", "")`;
  await page.waitFor(`${rows} === "mouseUp,mouseDown"`, { what: "the handlers" });
  await page.click('[data-name="Script"]');
  await page.eval(`(() => { const f = ${field}; f.setSelectionRange(0, 0); window.kept = f; })()`);
  await page.press("on x\nend x\n");
  await page.waitFor(`${rows} === "x,mouseUp,mouseDown"`, { what: "the new handler" });
  await page.waitFor(`${chosen} === "mouseUp"`, { what: "the caret's handler" });
  assert.ok(await page.eval(`${field} === window.kept`), "the field was not drawn again");
  // The caret goes up into it: no text changes, but the choice does.
  for (const type of ["keyDown", "keyUp"]) {
    await page.send("Input.dispatchKeyEvent", { type, key: "ArrowUp", code: "ArrowUp", windowsVirtualKeyCode: 38 });
  }
  await page.waitFor(`${chosen} === "x"`, { what: "the caret's new handler" });
  assert.ok(await page.eval(`${field} === window.kept`));
  const before = await page.eval(`${field}.value`);
  await page.eval(`document.execCommand("undo")`);
  assert.notEqual(await page.eval(`${field}.value`), before);
  if (process.env.XT_SHOT) {
    const { data } = await page.send("Page.captureScreenshot", { format: "png" });
    writeFileSync(`${process.env.XT_SHOT}-handlers.png`, Buffer.from(data, "base64"));
  }
  // A click in the list selects the handler's first line, and shows it.
  // (Undone, the line end before mouseUp is gone, so it isn't listed.)
  await page.waitFor(`${rows} === "x,mouseDown"`, { what: "the list after the undo" });
  await page.click('[data-name="Handlers"] .xt-list-row[data-line="2"]');
  await page.waitFor(`${field}.value.slice(${field}.selectionStart, ${field}.selectionEnd).startsWith("on mouseDown")`, { what: "its line" });
  assert.ok(await page.eval(`${field}.scrollTop > 100`), "scrolled to it");
});

test("putting the caret in a field doesn't draw it again (KEY-17)", { skip }, async () => {
  const page = await pageWith(`create field "F"
set the rect of field "F" to 20,20,220,120
put "one two" & return & "three" into field "F"
create field "G"
set the rect of field "G" to 20,140,220,180
create button "B"
set the rect of button "B" to 240,20,320,50
set the script of button "B" to "on mouseUp" & return & "select char 1 to 3 of field 1" & return & "put the selectedText" & return & "end mouseUp"
hide message box
put "set up"`);
  await waitForMessage(page, "set up");
  const field = (name) => `document.querySelector('[data-name="${name}"]')`;
  const drawn = () => page.eval("new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)))").then(() => new Promise((r) => setTimeout(r, 200)));
  await page.eval(`(window.kept = ${field("F")}, window.other = ${field("G")}, 0)`);
  await page.click('[data-name="F"]');
  await drawn();
  await page.key("ArrowLeft");
  await drawn();
  await page.click('[data-name="G"]');
  await drawn();
  assert.ok(await page.eval(`${field("F")} === window.kept && ${field("G")} === window.other`), "both fields stay");
  // One that a script makes is shown.
  await page.click('[data-name="B"]');
  await waitForMessage(page, "one");
  await page.waitFor(`${field("F")}.selectionStart === 0 && ${field("F")}.selectionEnd === 3`, { what: "the script's selection" });
});

test("the Script Editor has its own Script menu, and the IDE's Edit menu leaves script items to it", { skip }, async () => {
  // IDE-22.
  const page = await pageWith(`create button "Go"
set the script of button "Go" to "on x" & return & "put 1" & return & "put 2" & return & "end x"
edit the script of button "Go"
hide message box
put the menubar of stack "Script Editor"`);
  await waitForMessage(page, "Editor Menus");
  // The IDE's own Edit menu leaves them out.
  assert.doesNotMatch(readFileSync(new URL("./menubar.xtstack.html", import.meta.url), "utf8"), /Go to Line/);
  const bar = `[...document.querySelectorAll(".xt-window .xt-menubar-item")].map((b) => b.textContent.trim())`;
  await page.waitFor(`${bar}.includes("Script")`, { what: "the editor's Script menu" });
  await page.click({ selector: ".xt-window .xt-menubar-item", text: "Script" });
  const items = await page.eval(`[...document.querySelectorAll(".xt-menu-item")].map((i) => i.textContent).join("|")`);
  assert.match(items, /Go to Line/);
  assert.match(items, /Find Next/);
});

test("Find and Replace in the Script Editor, and undo after it", { skip }, async () => {
  // IDE-13: with an emoji before the match, which the page counts as two.
  const page = await pageWith(`create group "Menus"
create button "Edit" in group "Menus"
set the style of button "Edit" to "menu"
set the text of button "Edit" to "Find.../F" & return & "Find Next/G"
set the script of button "Edit" to "on menuPick pItem; xtEditorFindMenu pItem; end menuPick"
set the visible of group "Menus" to false
set the defaultMenubar to the long id of group "Menus"
create button "Go"
set the script of button "Go" to "on x -- 😀 cat" & return & "put cat" & return & "put dog" & return & "end x"
edit the script of button "Go"
hide message box
put "set up"`);
  await waitForMessage(page, "set up");
  const field = `document.querySelector('[data-name="Script"]')`;
  const selected = `${field}.value.slice(${field}.selectionStart, ${field}.selectionEnd)`;
  const shows = (text) => `${field}.value === ${JSON.stringify(text)}`;
  await page.click('[data-name="Script"]');
  await page.eval(`${field}.setSelectionRange(0, 0)`);
  await page.key("f", { ctrl: true });
  await page.waitFor(`document.activeElement?.dataset.name === "Find"`, { what: "the bar, ready to type in" });
  await page.press("cat\n");
  await page.waitFor(`${selected} === "cat"`, { what: "the first one" });
  const first = await page.eval(`${field}.selectionStart`);
  await page.key("g", { ctrl: true });
  await page.waitFor(`${selected} === "cat" && ${field}.selectionStart > ${first}`, { what: "the next one" });
  await page.click('[data-name="Replace With"]');
  await page.press("bird");
  if (process.env.XT_SHOT) {
    const { data } = await page.send("Page.captureScreenshot", { format: "png" });
    writeFileSync(`${process.env.XT_SHOT}-find.png`, Buffer.from(data, "base64"));
  }
  // One at a time: the one selected, then the next is found.
  await page.click('[data-name="Replace"]');
  await page.waitFor(`${shows("on x -- 😀 cat\nput bird\nput dog\nend x")} && ${selected} === "cat"`, { what: "one replaced" });
  await page.click('[data-name="Replace All"]');
  await page.waitFor(shows("on x -- 😀 bird\nput bird\nput dog\nend x"), { what: "all replaced" });
  // Each is taken back by itself, though a script did it and the clicks drew
  // the window again; and made again.
  await page.eval(`${field}.focus()`);
  await page.key("z", { ctrl: true });
  await page.waitFor(shows("on x -- 😀 cat\nput bird\nput dog\nend x"), { what: "the first undo" });
  await page.key("z", { ctrl: true });
  await page.waitFor(shows("on x -- 😀 cat\nput cat\nput dog\nend x"), { what: "the second undo" });
  await page.key("z", { ctrl: true, shift: true });
  await page.waitFor(shows("on x -- 😀 cat\nput bird\nput dog\nend x"), { what: "the redo" });
});

test("undo in a text field goes by words, and outlasts a redraw but not a script's change", { skip }, async () => {
  // KEY-12
  const page = await pageWith(`create field "Note"
set the rect of field "Note" to 10, 10, 210, 60
create button "Hi"
set the rect of button "Hi" to 10, 80, 110, 104
set the script of button "Hi" to "on mouseUp; set the label of me to the ticks; end mouseUp"
create button "Set"
set the rect of button "Set" to 120, 80, 220, 104
set the script of button "Set" to "on mouseUp; put 1 into field 1; end mouseUp"
hide message box
put "set up"`);
  await waitForMessage(page, "set up");
  const value = `document.querySelector('[data-name="Note"]').value`;
  const is = (text) => page.waitFor(`${value} === ${JSON.stringify(text)}`, { what: JSON.stringify(text) });
  const undo = (held = {}) => page.key("z", { ctrl: true, ...held });
  await page.click('[data-name="Note"]');
  await page.press("hello good world");
  await page.eval(`window.kept = document.querySelector('[data-name="Note"]')`);
  await page.click('[data-name="Hi"]');
  await page.waitFor(`document.querySelector('[data-name="Note"]') !== window.kept`, { what: "the redraw" });
  await page.eval(`document.querySelector('[data-name="Note"]').focus()`);
  await undo();
  await is("hello good ");
  await undo();
  await is("hello ");
  await undo({ shift: true });
  await is("hello good ");
  // Typing after an undo: there is nothing to redo.
  await page.press("bye");
  await undo({ shift: true });
  await is("hello good bye");
  // The engine has the text too, and a script's text is a fresh start.
  await page.click('[data-name="Set"]');
  await is("1");
  await page.eval(`document.querySelector('[data-name="Note"]').focus()`);
  await undo();
  await is("1");
});

test("Tab puts a script's indentation right, and undo takes it back", { skip }, async () => {
  // IDE-15
  const page = await pageWith(`create button "Go"
set the script of button "Go" to "on x" & return & "if a then" & return & "beep" & return & "end if" & return & "end x"
edit the script of button "Go"
hide message box
put "set up"`);
  await waitForMessage(page, "set up");
  const field = `document.querySelector('[data-name="Script"]')`;
  const shows = (text) => page.waitFor(`${field}.value === ${JSON.stringify(text)}`, { what: JSON.stringify(text) });
  await page.click('[data-name="Script"]');
  // After `be` of `beep`.
  await page.eval(`${field}.setSelectionRange(18, 18)`);
  for (const type of ["keyDown", "keyUp"]) {
    await page.send("Input.dispatchKeyEvent", { type, key: "ArrowLeft", code: "ArrowLeft", windowsVirtualKeyCode: 37 });
  }
  await page.key("Tab");
  await shows("on x\n  if a then\n    beep\n  end if\nend x");
  await page.waitFor(`${field}.selectionStart === 23 && document.activeElement === ${field}`, { what: "the caret in its place" });
  await page.key("z", { ctrl: true });
  await shows("on x\nif a then\nbeep\nend if\nend x");
});

test("the dictionary's page opens at a word", { skip }, async () => {
  // IDE-16: the word itself, not every entry with it in a name.
  const file = join(dir, "dictionary.html");
  writeFileSync(file, buildPage(readEntries()));
  const page = await browser.open(`${pathToFileURL(file).href}#word=beep`);
  const shown = `[...document.querySelectorAll("article:not(.hidden) h3")].map((h) => h.textContent).join()`;
  await page.waitFor(`${shown} === "beep"`, { what: "only beep" });
  await page.eval(`location.hash = "#word=menuPick"`);
  await page.waitFor(`${shown} === "menuPick"`, { what: "the next word" });
});

test("Help > User Guide opens the guide's page, with its Painting chapter", { skip }, async () => {
  // GDE-2: guide.html, beside the page as the bundle writes it.
  const file = join(dir, "tour-guide.html");
  writeFileSync(file, pageHtml);
  const page = await browser.open(pathToFileURL(file).href);
  await page.waitFor(`document.querySelector(".xt-top .xt-title")?.textContent === "Tour"`, { what: "the Tour to open", timeout: 10000 });
  await page.click({ selector: ".xt-menubar-item", text: "Help" });
  await page.click({ selector: ".xt-menu-item", text: "User Guide" });
  await page.waitFor(`[...document.querySelectorAll("iframe.xt-browser-frame")].some((f) => /guide\\.html$/.test(f.src))`, { what: "the guide's window" });
  const guide = await browser.open(pathToFileURL(join(dir, "guide.html")).href);
  await guide.waitFor(`document.getElementById("02-painting")?.querySelector("h2")?.textContent === "Painting"`, { what: "the Painting chapter" });
  assert.ok(await guide.eval(`[...document.querySelectorAll("nav a")].some((a) => a.textContent === "Painting")`));
  assert.ok(await guide.eval(`!!document.querySelector('a[href="dictionary.html#brush-property"]')`), "it links to the dictionary");
});

test("a right click while editing selects the object and opens its menu", { skip }, async () => {
  // IDE-12, MNU-30: with an item a stack added.
  const page = await pageWith(`create button "Go"
set the rect of button "Go" to 20, 20, 120, 44
create field "Note"
set the rect of field "Note" to 20, 60, 120, 100
set the script of this card to "on addItem; xtAddObjectMenuItem " & quote & "Say Name" & quote & ", " & quote & "sayName" & quote & ", " & quote & "button" & quote & "; end addItem" & return & "on sayName pObjects; put the name of pObjects; end sayName"
send "addItem" to this card
choose pointer tool
hide message box
put "set up"`);
  await waitForMessage(page, "set up");
  const rightClick = async (selector) => {
    const { x, y } = await page.eval(`(() => { const r = document.querySelector(${JSON.stringify(selector)}).getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2 }; })()`);
    for (const type of ["mousePressed", "mouseReleased"]) {
      await page.send("Input.dispatchMouseEvent", { type, x, y, button: "right", clickCount: 1 });
    }
    return { x, y };
  };
  const items = `[...document.querySelectorAll(".xt-menu .xt-menu-label")].map((i) => i.textContent).join()`;
  const at = await rightClick('[data-name="Go"]');
  await page.waitFor(`${items}.startsWith("Edit Script,") && ${items}.endsWith("Say Name")`, { what: "the button's menu" });
  const menu = await page.eval(`(() => { const r = document.querySelector(".xt-menu").getBoundingClientRect(); return [r.left, r.top]; })()`);
  assert.ok(Math.abs(menu[0] - at.x) < 3 && Math.abs(menu[1] - at.y) < 3, `${menu} at ${at.x},${at.y}`);
  if (process.env.XT_SHOT) {
    const { data } = await page.send("Page.captureScreenshot", { format: "png" });
    writeFileSync(`${process.env.XT_SHOT}-objectmenu.png`, Buffer.from(data, "base64"));
  }
  await page.click({ selector: ".xt-menu-item", text: "Say Name" });
  await waitForMessage(page, 'button "Go"');
  // The field has no such item; Edit Script opens its script.
  await rightClick('[data-name="Note"]');
  await page.waitFor(`${items}.endsWith("No Editing Handles")`, { what: "the field's menu" });
  await page.click({ selector: ".xt-menu-item", text: "Edit Script" });
  await page.waitFor(`document.querySelector('[data-name="Tabs"]')?.textContent.includes('field "Note"')`, { what: "its script" });
  // IDE-14: the editor is for typing in, though the Pointer tool is chosen.
  const place = `(() => { const r = document.querySelector('[data-name="Apply"]').getBoundingClientRect(); return r.left + "," + r.top; })()`;
  const before = await page.eval(place);
  await page.drag('[data-name="Apply"]', -60, -40);
  assert.equal(await page.eval(place), before);
  await page.click('[data-name="Script"]');
  await page.press("beep");
  await page.waitFor(`document.querySelector('[data-name="Script"]').value.includes("beep")`, { what: "the typing" });
});

test("words and snippets are offered as a script is typed", { skip }, async () => {
  // IDE-9, with real key presses.
  const page = await pageWith(`create button "Go"
edit the script of button "Go"
put "set up"`);
  await waitForMessage(page, "set up");
  const field = `document.querySelector('[data-name="Script"]')`;
  const value = () => page.eval(`${field}.value`);
  const chosen = `document.querySelector('.xt-choice[aria-selected=true] .xt-choice-label')?.textContent`;
  const selected = () => page.eval(`${field}.value.slice(${field}.selectionStart, ${field}.selectionEnd)`);
  await page.click('[data-name="Script"]');
  // A snippet: Tab puts it in, with the caret inside it.
  await page.press("mouseU");
  await page.waitFor(`${chosen} === "mouseUp"`, { what: "the mouseUp snippet" });
  await page.key("Tab");
  assert.equal(await value(), "on mouseUp\n  \nend mouseUp");
  // Tab goes through the stops, and the lines are indented to match.
  await page.press("repeat");
  await page.waitFor(`${chosen} === "repeat"`, { what: "the repeat snippet" });
  await page.key("Tab");
  assert.equal(await selected(), "i");
  await page.press("widgetNumber");
  await page.key("Tab");
  assert.equal(await selected(), "10");
  await page.press("3");
  await page.key("Tab");
  // A word of this script, found by some of its letters; Return alone
  // doesn't take it, an arrow and Return do.
  await page.press("put wdn");
  await page.waitFor(`${chosen} === "widgetNumber"`, { what: "the variable" });
  const place = await page.eval(`(() => { const a = document.querySelector(".xt-choices").getBoundingClientRect(), b = ${field}.getBoundingClientRect(); return a.left > b.left && a.top > b.top && a.top < b.bottom; })()`);
  assert.ok(place, "the choices are by the caret");
  await page.key("ArrowDown");
  await page.key("ArrowUp");
  await page.press("\n");
  const done = "on mouseUp\n  repeat with widgetNumber = 1 to 3\n    put widgetNumber\n  end repeat\nend mouseUp";
  assert.equal(await value(), done);
  await page.press("\nbeep");
  assert.equal(await value(), done.replace("put widgetNumber", "put widgetNumber\nbeep"));
  assert.equal(await page.eval(`document.querySelectorAll(".xt-choices").length`), 0);
  // All of it can be undone.
  for (let i = 0; i < 80 && (await value()) !== ""; i++) await page.eval(`document.execCommand("undo")`);
  assert.equal(await value(), "");
  // The engine has the field's text: it is what Apply sets.
  await page.press("fun");
  await page.waitFor(`${chosen} === "function"`, { what: "the function snippet" });
  await page.key("Tab");
  await page.press("twice");
  await page.key("Tab");
  assert.equal(await value(), "function twice pValue\n  \n  return empty\nend twice");
  await page.click('[data-name="Apply"]');
  await page.waitFor(`document.querySelector('[data-name="Status"]').value === "Applied."`, { what: "it to be applied" });
});

test("a snippet is put in from the Snippets menu, and a person's own can be added", { skip }, async () => {
  // IDE-9.
  const page = await pageWith(`create button "Go"
edit the script of button "Go"
put "set up"
hide message box`);
  await waitForMessage(page, "set up");
  const field = `document.querySelector('[data-name="Script"]')`;
  await page.click('[data-name="Script"]');
  await page.press("-- top\n");
  const pick = async (text) => {
    await page.click('[data-name="Snippets"]');
    await page.waitFor(`[...document.querySelectorAll(".xt-menu-label")].some((l) => l.textContent === ${JSON.stringify(text)})`, { what: text });
    await page.click({ selector: ".xt-menu-label", text });
  };
  await pick("mouseDown: When the mouse button goes down on it");
  await page.waitFor(`${field}.value === "-- top\\non mouseDown\\n  \\nend mouseDown"`, { what: "the snippet" });
  await page.press("beep");
  assert.equal(await page.eval(`${field}.value`), "-- top\non mouseDown\n  beep\nend mouseDown");
  await pick("Edit My Snippets...");
  await page.waitFor(`document.querySelector('[data-name="Text"]')?.value.includes("snippet hello")`, { what: "the snippets window" });
  await page.click('[data-name="Save"]');
  await page.waitFor(`[...document.querySelectorAll('[data-name="Status"]')].some((s) => s.value === "Saved.")`, { what: "them to be saved" });
  assert.ok(await page.eval(`Object.keys(localStorage).some((k) => k.endsWith("/Snippets.txt"))`));
  // Its window covers the Script Editor's here: close it.
  await page.eval(`[...document.querySelectorAll(".xt-window")].find((w) => w.querySelector('[data-name="Text"]')).querySelector("[aria-label^=Close]").click()`);
  await page.waitFor(`!document.querySelector('[data-name="Text"]')`, { what: "the snippets window to close" });
  await pick("hello: Say hello");
  await page.waitFor(`${field}.value.includes('answer "Hello, world!"')`, { what: "the person's own snippet" });
  // Building the menus warns of nothing.
  assert.deepEqual((await consoleLines(page)).filter((l) => l.includes("Warning")), []);
  if (process.env.XT_SHOT) {
    await page.click('[data-name="Script"]');
    await page.press("\nput mou");
    const { data } = await page.send("Page.captureScreenshot", { format: "png" });
    writeFileSync(`${process.env.XT_SHOT}-choices.png`, Buffer.from(data, "base64"));
  }
  await page.eval(`Object.keys(localStorage).filter((k) => k.startsWith("librextalk:")).forEach((k) => localStorage.removeItem(k))`);
});

test("a person's own script color set is added, used, and there at the next visit", { skip }, async () => {
  // IDE-8: from a file the page has, as one chosen in a dialog is.
  const page = await pageWith(`set the stackAppearance of this stack to "dark"
put "name, Ocean" & return & "keyword, #010203, #0A0B0C" into url "file:mine.txt"
edit the script of this card
set the stackAppearance of stack "Script Editor" to "dark"
put "on mouseUp" into field "Script" of stack "Script Editor"
xtAddScriptColors "mine.txt"
put the text of button "View" of stack "Script Editor"`);
  await waitForMessage(page, "!cHandler List\n!cLine Numbers\nA Window for Each Script\n-\nStandard\nHigh Contrast\nPlain\n-\n!cOcean\n-\nAdd Color Set...\nSave This Set As...");
  await page.waitFor(`getComputedStyle(document.querySelector('[data-name="Script"] + .xt-script-layer .xt-word-keyword')).color === "rgb(10, 11, 12)"`, { what: "the set's dark color" });
  assert.match(await page.eval(`atob(xtKept("scriptColors", ""))`), /^Ocean\nname, Ocean/);
  await page.eval(`Object.keys(localStorage).filter((k) => k.startsWith("librextalk:")).forEach((k) => localStorage.removeItem(k))`);
});

test("a button opens a stack as its menu, which can be torn off as a palette", { skip }, async () => {
  // MNU-28, MNU-29: a picker of shapes, four across.
  const page = await pageWith(`put the long id of this stack into tMain
create stack "Shapes"
set the tearOff of this stack to true
set the backColor of this stack to "white"
repeat with i = 1 to 8
  create graphic ("Shape" && i)
  set the style of graphic ("Shape" && i) to item (i mod 2 + 1) of "oval,rectangle"
  set the backColor of graphic ("Shape" && i) to item i of "red,orange,gold,green,teal,blue,purple,black"
  put ((i - 1) mod 4) * 30 + 5 into x
  put ((i - 1) div 4) * 30 + 5 into y
  set the rect of graphic ("Shape" && i) to x, y, x + 24, y + 24
end repeat
set the rect of this stack to 0, 0, 125, 65
close this stack
set the defaultStack to tMain
create button "Shape"
set the style of button "Shape" to "menu"
set the menuMode of button "Shape" to "popup"
set the menuName of button "Shape" to "Shapes"
set the rect of button "Shape" to 20, 20, 120, 44
set the script of button "Shape" to "on menuPick pItem; put picked && pItem; end menuPick"
hide message box`);
  const menu = `document.querySelector(".xt-stack-menu")`;
  const open = async () => {
    await page.click('[data-name="Shape"]');
    await page.waitFor(menu, { what: "the menu" });
  };
  await open();
  if (process.env.XT_SHOT) {
    const { data } = await page.send("Page.captureScreenshot", { format: "png" });
    writeFileSync(`${process.env.XT_SHOT}-shapes.png`, Buffer.from(data, "base64"));
  }
  // It has no title or buttons, and opens on the page's screen.
  assert.equal(await page.eval(`${menu}.querySelector(".xt-close")`), null);
  await page.click('[data-name="Shape 6"]');
  await waitForMessage(page, "picked Shape 6");
  await page.waitFor(`!${menu}`, { what: "the menu to close" });
  // Escape and a click elsewhere choose nothing; the click does nothing else.
  await open();
  await page.key("Escape");
  await page.waitFor(`!${menu}`, { what: "Escape to close it" });
  await open();
  await page.click(".xt-menu-shade");
  await page.waitFor(`!${menu}`, { what: "a click elsewhere to close it" });
  assert.equal((await messages(page)).filter((m) => m.startsWith("picked")).length, 1);
  // Dragged off by its strip, it stays, and still reports to its button.
  await open();
  await page.drag(".xt-tear-off > .xt-titlebar", 150, 60);
  await page.waitFor(`document.querySelector(".xt-mode-palette [data-name='Shape 3']")`, { what: "the palette" });
  assert.equal(await page.eval(`document.querySelector(".xt-menu-shade")`), null);
  await page.click('[data-name="Shape 3"]');
  await waitForMessage(page, "picked Shape 3");
  await page.click('[data-name="Shape 4"]');
  await waitForMessage(page, "picked Shape 4");
  assert.ok(await page.eval(`!!document.querySelector(".xt-mode-palette [data-name='Shape 3']")`));
});

test("the IDE keeps the scriptTextFont and scriptTextSize in its page", { skip }, async () => {
  // IDE-7.
  const page = await pageWith(`set the scriptTextFont to "It's Mono"
set the scriptTextSize to 17
xtKeepScriptText
set the scriptTextFont to "Courier"
set the scriptTextSize to 9
xtReadScriptText
put the scriptTextFont && the scriptTextSize`);
  await waitForMessage(page, "It's Mono 17");
  await page.eval(`localStorage.removeItem("librextalk:kept:scriptText")`);
});

test("the page measures the room a control's text needs", { skip }, async () => {
  // MSR-1: what is drawn decides, so a longer text needs more.
  const page = await pageWith(`create button "B"
set the label of button "B" to "A button with quite a long label on it"
put the formattedWidth of button "B" into w
create field "F"
set the rect of field "F" to "0,40,120,80"
put "several words that take up some room" into field "F"
put the formattedWidth of field "F" into f
put the formattedHeight of field "F" into h
set the dontWrap of field "F" to true
put the formattedWidth of field "F" into long
put the formattedHeight of field "F" into one
put w && f && h && long && one`);
  const status = await page.eval(`document.getElementById("status").textContent`);
  const shown = (await messages(page)).at(-1) ?? "";
  const [w, f, h, long, one] = shown.split(" ").map(Number);
  // The sizes are in every failure, since fonts differ between systems.
  const say = `sizes ${shown}; status: ${status}`;
  assert.ok(w > 150 && w < 400, `the button's width: ${say}`);
  assert.ok(f > 60 && f <= 120, `the wrapped field's width: ${say}`);
  assert.ok(h > one, `wrapped text is taller: ${say}`);
  assert.ok(long > 150, `the unwrapped field's width: ${say}`);
  assert.ok(one > 10 && one < 40, `one line's height: ${say}`);
  assert.equal(await page.eval(`document.querySelectorAll(".xt-top .xt-field").length`), 1, "nothing left behind");
});

test("with fixedLineHeight, every measured line is textHeight tall", { skip }, async () => {
  // MSR-1 with TBL-4: one line is textHeight plus the field's edges, and
  // wrapped into two lines, twice textHeight plus the same edges, whatever
  // the font. No scrollbar is counted for a line too long to show.
  const page = await pageWith(`create field "F"
set the rect of field "F" to "0,40,120,80"
set the textHeight of field "F" to 20
set the fixedLineHeight of field "F" to true
put "several words that take up some room" into field "F"
set the dontWrap of field "F" to true
put the formattedHeight of field "F" into one
put "several words" & return & "that take" into field "F"
put the formattedHeight of field "F" into two
put one && two`);
  const shown = (await messages(page)).at(-1) ?? "";
  const [one, two] = shown.split(" ").map(Number);
  assert.equal(two - one, 20, `one more line is 20 more: ${shown}`);
  assert.ok(one >= 20 && one < 32, `one line and the edges: ${shown}`);
});

test("in a native app, the stack and the real window follow each other", { skip }, async () => {
  // STA-7, STA-8, and GEO-1. The page is given the message port the app
  // would, and its view changes size as a real window does.
  const { XtEngine } = await import("../crates/xt-wasm/js/xt.mjs");
  const { buildPage, engineBytes } = await import("../tools/bundler.mjs");
  const engine = await XtEngine.instantiate(await engineBytes());
  let stackText = "";
  await engine.runScript(
    `create stack "Follow"
set the rect of this stack to "40,40,340,240"
create button "Close"
set the rect of button "Close" to "200,20,280,48"
put true into g["Master"]
put true into g["Master,moveH"]
put true into g["Master,moveHAbsolute"]
put "card" into g["Master,moveHObjectRef"]
put "Right" into g["Master,moveHObjectSide"]
put -60 into g["Master,moveHDistance"]
set the cREVGeometry of button "Close" to g
set the script of button "Close" to "on mouseUp" & return & "set the rect of this stack to " & quote & "90,80,510,380" & quote & return & "end mouseUp"
save this stack as "follow.xtstack.html"`,
    { save: async (req) => (stackText = req.text) },
  );
  const html = await buildPage("web/player.html", { XT_STACK_NAME: "follow.xtstack.html", XT_STACK_TEXT: stackText });
  const file = join(dir, "Follow.html");
  writeFileSync(file, html.replace("<head>", `<head><script>
    window.fits = [];
    window.ipc = { postMessage(m) {
      if (!m.startsWith("fit")) return;
      fits.push(m.split("\\n").join(" "));
      const [, , width, height] = m.split("\\n");
      Object.assign(document.getElementById("screen-view").style, { width: width + "px", height: height + "px" });
    } };
  </script>`));
  const page = await browser.open(pathToFileURL(file).href);
  await page.waitFor(`document.title === "Follow"`, { what: "the stack to open", timeout: 10000 });
  const gap = `(() => {
    const button = document.querySelector(".xt-top .xt-button").getBoundingClientRect();
    const view = document.getElementById("screen-view").getBoundingClientRect();
    return Math.round(view.right - (button.left + button.right) / 2);
  })()`;
  await page.waitFor(`document.querySelector(".xt-top > .xt-titlebar") === null || getComputedStyle(document.querySelector(".xt-top > .xt-titlebar")).display === "none"`, { what: "the frameless stack" });
  await page.eval(`{ const v = document.getElementById("screen-view"); v.style.width = "500px"; v.style.height = "350px"; }`);
  await page.waitFor(`${gap} === 60`, { what: "the button to follow the window's edge" });
  // The person's change is never sent back as if a script had made it.
  await new Promise((r) => setTimeout(r, 700));
  assert.deepEqual(await page.eval(`fits`), ["fit Follow 300 200"]);
  // A script's is, and the stack stays in its window's corner.
  await page.click(".xt-button");
  await page.waitFor(`fits.length === 2`, { what: "the window to follow the stack" });
  await new Promise((r) => setTimeout(r, 700));
  assert.deepEqual(await page.eval(`fits`), ["fit Follow 300 200", "fit Follow 420 300"]);
  assert.equal(await page.eval(gap), 60);
  assert.deepEqual(
    await page.eval(`(() => { const f = document.querySelector(".xt-top"); return [f.offsetLeft, f.offsetTop, f.offsetWidth, f.offsetHeight]; })()`),
    [0, 0, 420, 300],
  );
});

test("in a native app, a script that moves its stack moves the real window", { skip }, async () => {
  // STA-9. The page talks to a stand-in for the program.
  const { XtEngine } = await import("../crates/xt-wasm/js/xt.mjs");
  const { buildPage, engineBytes } = await import("../tools/bundler.mjs");
  const engine = await XtEngine.instantiate(await engineBytes());
  let stackText = "";
  await engine.runScript(
    `create stack "Mover"
set the rect of this stack to "120,90,420,290"
create button "Go"
set the rect of button "Go" to "10,10,290,40"
set the script of button "Go" to "on mouseUp" & return & "set the label of me to the rect of this stack && the working screenRect && the number of lines of the screenRects" & return & "set the topLeft of this stack to " & quote & "200,150" & quote & return & "end mouseUp"
save this stack as "mover.xtstack.html"`,
    { save: async (req) => (stackText = req.text) },
  );
  const html = await buildPage("web/player.html", { XT_STACK_NAME: "mover.xtstack.html", XT_STACK_TEXT: stackText });
  const file = join(dir, "Mover.html");
  writeFileSync(file, html.replace("<head>", `<head><script>
    window.places = [];
    window.xtNativeApp = { key: "k", menus: "" };
    const tell = (x, y) => ({ x, y, screens: [{ rect: "0,0,1400,900", working: "0,38,1400,830" }, { rect: "1400,0,2400,800", working: null }] });
    window.ipc = { postMessage(m) {
      if (m.startsWith("{")) {
        const { id, op } = JSON.parse(m);
        if (op === "window") setTimeout(() => xtNative.reply(id, { ok: true, value: tell(300, 200) }));
      } else if (m.startsWith("place")) {
        const [, x, y] = m.split("\\n").map(Number);
        places.push(x + "," + y);
        setTimeout(() => xtNative.placed(tell(x, y)), 50);
      } else if (m.startsWith("fit")) {
        const [, , width, height] = m.split("\\n");
        Object.assign(document.getElementById("screen-view").style, { width: width + "px", height: height + "px" });
      }
    } };
  </script>`));
  const page = await browser.open(pathToFileURL(file).href);
  // The window opens where the stack was saved.
  await page.waitFor(`places.length === 1`, { what: "the window's first place", timeout: 10000 });
  await new Promise((r) => setTimeout(r, 700));
  // The person drags the window: the stack knows, and nothing is sent back.
  await page.eval(`xtNative.placed(tell(500, 400))`);
  await new Promise((r) => setTimeout(r, 200));
  await page.click(".xt-button");
  await page.waitFor(`document.querySelector(".xt-button").textContent === "500,400,800,600 0,38,1400,830 2"`, { what: "the stack's place on the screen" });
  await page.waitFor(`places.length === 2`, { what: "the window to move" });
  await new Promise((r) => setTimeout(r, 700));
  assert.deepEqual(await page.eval(`places`), ["120,90", "200,150"]);
  assert.deepEqual(await page.eval(`(() => { const f = document.querySelector(".xt-top"); return [f.offsetLeft, f.offsetTop]; })()`), [0, 0]);
});

test("in a native app, an image linked by a relative path shows the file beside its stack", { skip }, async () => {
  // MED-10. The stand-in program has one picture on its disk; the button
  // says where the stack is, as opening it from the disk would.
  const png = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==";
  const { XtEngine } = await import("../crates/xt-wasm/js/xt.mjs");
  const { buildPage, engineBytes } = await import("../tools/bundler.mjs");
  const engine = await XtEngine.instantiate(await engineBytes());
  let stackText = "";
  await engine.runScript(
    `create stack "Album"
create button "Place"
set the script of button "Place" to "on mouseUp" & return & "set the filename of this stack to " & quote & "/stacks/album.xtstack.html" & quote & return & "end mouseUp"
create image "Beside"
set the filename of image "Beside" to "art/dot.png"
set the topLeft of image "Beside" to "20,60"
save this stack as "album.xtstack.html"`,
    { save: async (req) => (stackText = req.text) },
  );
  const html = await buildPage("web/player.html", { XT_STACK_NAME: "album.xtstack.html", XT_STACK_TEXT: stackText });
  const file = join(dir, "Album.html");
  writeFileSync(file, html.replace("<head>", () => `<head><script>
    window.xtNativeApp = { key: "k", menus: "" };
    window.reads = [];
    window.ipc = { postMessage(m) {
      if (!m.startsWith("{")) return;
      const { id, op, path } = JSON.parse(m);
      if (!id) return;
      if (op === "read") reads.push(path);
      const there = op === "read" && path === "/stacks/art/dot.png";
      setTimeout(() => xtNative.reply(id, there ? { ok: true, value: "${png}" } : { ok: false, error: "Can't " + op }));
    } };
  </script>`));
  const page = await browser.open(pathToFileURL(file).href);
  await page.waitFor(`document.querySelector(".xt-button")`, { what: "the stack", timeout: 10000 });
  await page.click(".xt-button");
  await page.waitFor(`document.querySelector('img[data-name="Beside"]')?.naturalWidth === 1`, { what: "the picture beside the stack" });
  assert.deepEqual(await page.eval(`reads`), ["/stacks/art/dot.png"]);
});

test("a standalone's fullscreen stack asks for the whole screen, and Escape gives the window back", { skip }, async () => {
  // WIN-53. The stand-in program makes the view as large as its screen.
  const { XtEngine } = await import("../crates/xt-wasm/js/xt.mjs");
  const { buildPage, engineBytes } = await import("../tools/bundler.mjs");
  const engine = await XtEngine.instantiate(await engineBytes());
  let stackText = "";
  await engine.runScript(
    `create stack "Show"
set the rect of this stack to "120,90,420,290"
create button "Go"
set the rect of button "Go" to "10,10,290,40"
set the script of button "Go" to "on mouseUp" & return & "set the fullscreen of this stack to true" & return & "end mouseUp"
set the script of this stack to "on resizeStack w, h" & return & "set the label of button 1 to the label of button 1 && w & comma & h" & return & "end resizeStack"
save this stack as "show.xtstack.html"`,
    { save: async (req) => (stackText = req.text) },
  );
  const html = await buildPage("web/player.html", { XT_STACK_NAME: "show.xtstack.html", XT_STACK_TEXT: stackText });
  const file = join(dir, "Show.html");
  writeFileSync(file, html.replace("<head>", `<head><script>
    window.asked = [];
    window.xtNativeApp = { key: "k", menus: "" };
    let last = "";
    const size = (w, h) => Object.assign(document.getElementById("screen-view").style, { width: w + "px", height: h + "px" });
    const tell = (x, y) => ({ x, y, screens: [{ rect: "0,0,700,500", working: "0,38,700,480" }] });
    window.ipc = { postMessage(m) {
      if (m.startsWith("{")) {
        const { id, op, on } = JSON.parse(m);
        if (op === "window") setTimeout(() => xtNative.reply(id, { ok: true, value: tell(120, 90) }));
        if (op !== "engineFullscreen") return;
        asked.push("full " + on);
        setTimeout(() => { on ? size(700, 500) : size(...last.split(",")); xtNative.placed(on ? tell(0, 0) : tell(120, 90)); }, 50);
      } else if (m.startsWith("fit")) {
        last = m.split("\\n").slice(2).join();
        asked.push("fit " + last);
        size(...last.split(","));
      } else if (m.startsWith("place")) asked.push(m.split("\\n").join(" "));
    } };
  </script>`));
  const page = await browser.open(pathToFileURL(file).href);
  await page.waitFor(`document.title === "Show" && asked.length > 0 && !!document.querySelector(".xt-button")`, { what: "the stack to open", timeout: 10000 });
  await new Promise((r) => setTimeout(r, 700));
  const before = await page.eval(`asked.length`);
  await page.click(".xt-button");
  await page.waitFor(`document.querySelector(".xt-full-room")?.clientWidth === 700`, { what: "the screen to be filled" });
  await new Promise((r) => setTimeout(r, 700));
  await page.key("Escape");
  await page.waitFor(`!document.querySelector(".xt-fullscreen") && document.querySelector(".xt-top .xt-card").offsetWidth === 300`, { what: "the window again" });
  await new Promise((r) => setTimeout(r, 700));
  assert.deepEqual(await page.eval(`asked.slice(${before})`), ["full true", "full false"]);
  // One resizeStack each way: not one for each size on the way.
  assert.equal(await page.eval(`document.querySelector(".xt-button").textContent.trim()`), "700,500 300,200");
});

test("in a native app, each stack gets a system window of its own, with one engine", { skip }, async () => {
  // STA-11 to STA-16. The page stands in for the app as above; Chrome's
  // window.open gives the real windows. A click in one stack's window
  // reaches the one engine, whose handler changes the other's window, and
  // closing a window closes its stack.
  const url = autorunPage(`create stack "Main"
set the rect of stack "Main" to 100,120,400,320
set the script of stack "Main" to "on greet pWho" & return & "set the label of button 1 of stack " & quote & "Main" & quote & " to pWho" & return & "end greet"
go stack "Main"
create button "Main button"
set the script of it to "on mouseUp" & return & "set the label of me to the number of lines of the openStacks" & return & "end mouseUp"
create stack "Palette"
set the rect of stack "Palette" to 500,120,700,220
go stack "Palette"
create button "Ping"
set the script of it to "on mouseUp" & return & "send " & quote & "greet Ping" & quote & " to stack " & quote & "Main" & quote & return & "end mouseUp"
put "set up"`);
  const file = fileURLToPath(url.replace(/#.*/, ""));
  writeFileSync(
    file,
    readFileSync(file, "utf8").replace(
      "<head>",
      `<head><script>
    window.xtNativeApp = { key: "k", menus: "" };
    window.ipc = { postMessage() {} };
    window.opened = [];
    const open = window.open.bind(window);
    window.open = (...args) => { const w = open(...args); opened.push(w); return w; };
  </script>`,
    ),
  );
  const page = await browser.open(url);
  await waitForMessage(page, "set up");
  // The engine's first stack (Untitled), Main, Palette, and the Message
  // Box, which is a stack too (STA-19).
  await page.waitFor(`opened.length >= 4`, { what: "a system window for each stack" });
  const titles = await page.eval(`opened.filter((w) => !w.closed).map((w) => w.document.title).sort()`);
  assert.deepEqual(titles, ["Main", "Message Box", "Palette", "Untitled"]);
  // The page itself draws none of them.
  assert.equal(await page.eval(`document.querySelectorAll("#screen-view .xt-window").length`), 0);
  const win = (title) => `opened.find((w) => !w.closed && w.document.title === ${JSON.stringify(title)})`;
  // Drawn without a frame of their own: the system's is around them.
  assert.equal(await page.eval(`${win("Palette")}.document.querySelectorAll(".xt-titlebar:not([hidden])").length`), 0);
  // A click in Palette's window: its handler sends to Main, whose window
  // shows the change.
  await page.eval(`${win("Palette")}.document.querySelector(".xt-button").click()`);
  await page.waitFor(`${win("Main")}.document.querySelector(".xt-button").textContent === "Ping"`, {
    what: "Main's window to show what Palette's handler did",
  });
  // Closing Palette's window closes the stack.
  await page.eval(`${win("Palette")}.close()`);
  await page.waitFor(`!${win("Palette")}`, { what: "Palette's window to close" });
  await page.eval(`${win("Main")}.document.querySelector(".xt-button").click()`);
  await page.waitFor(`${win("Main")}.document.querySelector(".xt-button").textContent !== "Ping"`, {
    what: "Main's button to count the open stacks",
    timeout: 5000,
  });
  const left = await page.eval(`${win("Main")}.document.querySelector(".xt-button").textContent`);
  // Untitled and Main, plus the Message Box stack the page keeps.
  const still = await page.eval(`opened.filter((w) => !w.closed).map((w) => w.document.title).sort()`);
  assert.deepEqual(still, ["Main", "Message Box", "Untitled"], `open stacks: ${left}`);
});

test("in a native app, an image and a graphic in a stack's own window get their mouse messages", { skip }, async () => {
  // STA-11 (maintainer's question, 2026-12-17): a press and release in a
  // stack's system window reach the one engine, as in the page.
  const url = autorunPage(`create stack "Pics"
set the rect of stack "Pics" to 100,120,400,320
go stack "Pics"
create image "Pic"
set the rect of image "Pic" to "20,20,120,100"
set the script of image "Pic" to "on mouseDown" & return & "put down" & return & "end mouseDown" & return & "on mouseUp" & return & "put up" & return & "end mouseUp"
create graphic "Box"
set the style of graphic "Box" to "rectangle"
set the filled of graphic "Box" to true
set the rect of graphic "Box" to "150,20,250,100"
set the script of graphic "Box" to "on mouseUp" & return & "put shape" & return & "end mouseUp"
put "set up"`);
  const file = fileURLToPath(url.replace(/#.*/, ""));
  writeFileSync(
    file,
    readFileSync(file, "utf8").replace(
      "<head>",
      `<head><script>
    window.xtNativeApp = { key: "k", menus: "" };
    window.ipc = { postMessage() {} };
    window.opened = [];
    const open = window.open.bind(window);
    window.open = (...args) => { const w = open(...args); opened.push(w); return w; };
  </script>`,
    ),
  );
  const page = await browser.open(url);
  await waitForMessage(page, "set up");
  const win = `opened.find((w) => !w.closed && w.document.title === "Pics")`;
  await page.waitFor(`!!(${win})?.document.querySelector(".xt-image")`, { what: "Pics in its own window" });
  // A press, a release, and the click a browser makes of them, in that
  // window, at the part's middle.
  const press = (selector) =>
    page.eval(`(() => {
      const w = ${win};
      const el = w.document.querySelector(${JSON.stringify(selector)});
      const r = el.getBoundingClientRect();
      const at = { bubbles: true, cancelable: true, view: w, clientX: r.left + r.width / 2, clientY: r.top + r.height / 2, button: 0, buttons: 1, pointerId: 1, isPrimary: true, pointerType: "mouse" };
      el.dispatchEvent(new w.PointerEvent("pointerdown", at));
      el.dispatchEvent(new w.PointerEvent("pointerup", { ...at, buttons: 0 }));
      el.dispatchEvent(new w.MouseEvent("click", { ...at, buttons: 0 }));
    })()`);
  await press(".xt-image");
  await waitForMessage(page, "down");
  await waitForMessage(page, "up");
  await press(".xt-graphic");
  await waitForMessage(page, "shape");
});

for (const popups of [false, true]) test(`in a native app, a right click while editing opens ${popups ? "the system's menu" : "the menu in the stack's own window"}`, { skip }, async () => {
  // IDE-12, STA-11 (maintainer's report, 2026-12-16).
  const url = autorunPage(`create stack "Main"
set the rect of stack "Main" to 100,120,600,620
go stack "Main"
create button "Go"
set the rect of button "Go" to 20, 20, 120, 44
choose pointer tool
put "set up"`);
  const file = fileURLToPath(url.replace(/#.*/, ""));
  writeFileSync(
    file,
    readFileSync(file, "utf8").replace(
      "<head>",
      `<head><script>
    window.xtNativeApp = { key: "k", menus: "", popups: ${popups} };
    window.sent = [];
    window.ipc = { postMessage(m) {
      let req;
      try { req = JSON.parse(m); } catch { return; }
      sent.push(req);
      // The Script Editor looks for color sets and snippets: there are none.
      if (req.op === "list" || req.op === "read") queueMicrotask(() => xtNative.reply(req.id, { ok: false, error: "no such file" }));
      // VFS-1: no file or folder is there; making and deleting work.
      if (req.op === "exists") queueMicrotask(() => xtNative.reply(req.id, { ok: true, value: false }));
      if (req.op === "createFolder" || req.op === "deletePath") queueMicrotask(() => xtNative.reply(req.id, { ok: true, value: null }));
    } };
    window.opened = [];
    const open = window.open.bind(window);
    window.open = (...args) => { const w = open(...args); opened.push(w); return w; };
  </script>`,
    ),
  );
  const page = await browser.open(url);
  await waitForMessage(page, "set up");
  const main = `opened.find((w) => !w.closed && w.document.title === "Main")`;
  await page.waitFor(`${main}?.document.querySelector(".xt-editing")`, { what: "Main to be edited" });
  const rightClick = () => page.eval(`(() => {
    const w = ${main};
    const r = w.document.querySelector('[data-name="Go"]').getBoundingClientRect();
    const at = { clientX: r.left + 9, clientY: r.top + 9, button: 2, bubbles: true, cancelable: true, view: w };
    const card = w.document.querySelector(".xt-card");
    card.dispatchEvent(new w.PointerEvent("pointerdown", { ...at, buttons: 2 }));
    card.dispatchEvent(new w.MouseEvent("contextmenu", at));
  })()`);
  await rightClick();
  if (!popups) {
    await page.waitFor(`${main}.document.querySelector(".xt-menu-item")?.textContent.includes("Edit Script")`, { what: "the menu in Main's window" });
    return;
  }
  // MNU-32: the app is asked for it, and its choice comes back as one from
  // the menu bar does.
  const asked = `sent.find((m) => m.op === "popupMenu")`;
  await page.waitFor(asked, { what: "the app to be asked for the menu" });
  const { seq, x, y, menus } = await page.eval(asked);
  assert.ok(seq > 0 && x > 20 && y > 20);
  assert.match(menus[0].items[0].label, /Edit Script/);
  assert.equal(await page.eval(`${main}.document.querySelectorAll(".xt-menu").length`), 0);
  await page.eval(`xtNative.menu(${JSON.stringify(menus[0].ref)}, "1")`);
  await page.waitFor(`opened.some((w) => !w.closed && w.document.title.includes("Script"))`, { what: "the Script Editor's window" });
});

test("in a Mac app, a menu button's menu is the system's", { skip }, async () => {
  // MNU-32: asked for where the page would have drawn it.
  const url = autorunPage(`create stack "Main"
set the rect of stack "Main" to 100,120,300,240
go stack "Main"
create button "Size"
set the style of button "Size" to "menu"
set the menuMode of button "Size" to "option"
set the text of button "Size" to "Small" & return & "Large" & return & "More" & return & tab & "Huge"
set the rect of button "Size" to "20,20,140,44"
put "set up"`);
  const file = fileURLToPath(url.replace(/#.*/, ""));
  writeFileSync(
    file,
    readFileSync(file, "utf8").replace(
      "<head>",
      `<head><script>
    window.xtNativeApp = { key: "k", menus: "", popups: true };
    window.sent = [];
    window.ipc = { postMessage(m) { try { sent.push(JSON.parse(m)); } catch { /* not a request */ } } };
    window.opened = [];
    const open = window.open.bind(window);
    window.open = (...args) => { const w = open(...args); opened.push(w); return w; };
  </script>`,
    ),
  );
  const page = await browser.open(url);
  await waitForMessage(page, "set up");
  const button = `opened.find((w) => !w.closed && w.document.title === "Main")?.document.querySelector(".xt-button")`;
  await page.waitFor(button, { what: "the button" });
  await page.eval(`${button}.click()`);
  const asked = `sent.find((m) => m.op === "popupMenu")`;
  await page.waitFor(asked, { what: "the app to be asked for the menu" });
  const { x, y, menus } = await page.eval(asked);
  // MNU-45: an option menu's opens over it, at the item it is set to.
  assert.deepEqual([x, y, menus[0].over, menus[0].items.map((i) => i.label)], [20, 21, 1, ["Small", "Large", "More", "Huge"]]);
  assert.deepEqual(menus[0].items.map((i) => i.depth), [0, 0, 0, 1]);
  await page.eval(`xtNative.menu(${JSON.stringify(menus[0].ref)}, "2")`);
  await page.waitFor(`${button}.textContent.startsWith("Large")`, { what: "the choice as its label" });
  // One in a submenu, by its line.
  await page.eval(`xtNative.menu(${JSON.stringify(menus[0].ref)}, "4")`);
  await page.waitFor(`${button}.textContent.startsWith("Huge")`, { what: "the submenu's choice" });
});

test("in a native app, a press and release in a stack's window send mouseUp, even when it was redrawn between", { skip }, async () => {
  // STA-11: the release comes to the stack's own system window, not the
  // page's. A press that brings the window forward redraws it, so the
  // browser sends no "click"; the release must still send mouseUp (it once
  // took a second click).
  const url = autorunPage(`create stack "Main"
set the rect of stack "Main" to 100,120,400,320
go stack "Main"
create button "Press"
set the script of it to "on mouseDown" & return & "set the label of me to pressed" & return & "end mouseDown" & return & "on mouseUp" & return & "put up" & return & "end mouseUp"
put "set up"`);
  const file = fileURLToPath(url.replace(/#.*/, ""));
  writeFileSync(
    file,
    readFileSync(file, "utf8").replace(
      "<head>",
      `<head><script>
    window.xtNativeApp = { key: "k", menus: "" };
    window.ipc = { postMessage() {} };
    window.opened = [];
    const open = window.open.bind(window);
    window.open = (...args) => { const w = open(...args); opened.push(w); return w; };
  </script>`,
    ),
  );
  const page = await browser.open(url);
  await waitForMessage(page, "set up");
  const main = `opened.find((w) => !w.closed && w.document.title === "Main")`;
  await page.waitFor(`${main}?.document.querySelector(".xt-button")`, { what: "Main's button" });
  // Pressed: mouseDown changes the label, which draws a new button.
  await page.eval(`(() => {
    const w = ${main};
    const b = w.document.querySelector(".xt-button");
    const r = b.getBoundingClientRect();
    window.at = { clientX: r.left + 5, clientY: r.top + 5, button: 0, bubbles: true, view: w };
    b.dispatchEvent(new w.PointerEvent("pointerdown", { ...at, buttons: 1 }));
  })()`);
  await page.waitFor(`${main}.document.querySelector(".xt-button").textContent === "pressed"`, { what: "the redraw" });
  await page.eval(`(() => {
    const w = ${main};
    w.document.querySelector(".xt-button").dispatchEvent(new w.PointerEvent("pointerup", window.at));
  })()`);
  await waitForMessage(page, "up");
});

test("the IDE warns before it ends with the person's stacks not saved, unless told not to", { skip }, async () => {
  // IDE-4: the page lists the person's stacks whose xtChanged is true,
  // leaving out the IDE's own; closing the page asks the browser's
  // question; the app's Quit is held while xtConfirmQuit asks, and Quit
  // in the alert ends the program. With the warning off, Quit goes ahead.
  const url = autorunPage(`create stack "Mine"
create button "Leave"
set the script of button "Leave" to "on mouseUp" & return & "quit" & return & "end mouseUp"
put "set up"`);
  const file = fileURLToPath(url.replace(/#.*/, ""));
  writeFileSync(
    file,
    readFileSync(file, "utf8").replace(
      "<head>",
      `<head><script>
    window.xtNativeApp = { key: "k", menus: "" };
    window.sent = [];
    window.ipc = { postMessage(text) {
      let req;
      try { req = JSON.parse(text); } catch { return; }
      sent.push(req.op);
    } };
    try { localStorage.removeItem("xtWarnAboutUnsaved"); } catch {}
    window.opened = [];
    const open = window.open.bind(window);
    window.open = (...args) => { const w = open(...args); opened.push(w); return w; };
  </script>`,
    ),
  );
  const page = await browser.open(url);
  await waitForMessage(page, "set up");
  assert.equal(await page.eval("xtUnsavedStacks()"), "Mine");
  const leaving = `(() => { const e = new Event("beforeunload", { cancelable: true }); window.dispatchEvent(e); return e.defaultPrevented; })()`;
  assert.equal(await page.eval(leaving), true);
  // The alert shows in the front stack's window.
  const alert = `[document, ...opened.filter((w) => !w.closed).map((w) => w.document)].map((d) => d.querySelector("dialog[open]")).find(Boolean)`;
  await page.eval("xtNative.quitAsked()");
  await page.waitFor(`!!${alert}`, { what: "the alert" });
  assert.ok(await page.eval(`sent.includes("quitHeld") && !sent.includes("quit")`), "held while it asks");
  assert.match(await page.eval(`${alert}.textContent`), /Mine/);
  await page.eval(`[...${alert}.querySelectorAll("button")].find((b) => b.textContent === "Quit").click()`);
  await page.waitFor(`sent.includes("quit")`, { what: "the quit" });
  // Off: no question, from the browser or the IDE.
  await page.eval("xtWarnAboutUnsaved(false)");
  assert.equal(await page.eval(leaving), false);
  await page.eval("sent.length = 0; xtNative.quitAsked()");
  assert.deepEqual(await page.eval("sent"), ["quit"]);
  // QIT-2: a script's quit is the same as the person's.
  await page.eval("sent.length = 0");
  await page.eval(`(() => { const w = opened.find((w) => !w.closed && [...w.document.querySelectorAll(".xt-button")].some((b) => b.textContent.trim() === "Leave")); [...w.document.querySelectorAll(".xt-button")].find((b) => b.textContent.trim() === "Leave").click(); })()`);
  await page.waitFor(`sent.includes("quit")`, { what: "the script's quit" });
  await page.eval("xtWarnAboutUnsaved(true)");
});

test("in a native app, a modal stack and an answer dialog keep the other system windows waiting", { skip }, async () => {
  // STA-17. As above, the page stands in for the app. A modal stack's
  // window leaves the others inert until it closes; `answer` shows in the
  // front stack's window, not in the page behind it, and the others wait
  // for it too.
  const url = autorunPage(`create stack "Main"
set the rect of stack "Main" to 100,120,400,320
go stack "Main"
create button "Ask"
set the script of it to "on mouseUp" & return & "answer " & quote & "Hello" & quote & " with " & quote & "No" & quote & " or " & quote & "Yes" & quote & return & "set the label of me to it" & return & "end mouseUp"
create stack "Dialog"
set the rect of stack "Dialog" to 150,150,350,250
go stack "Dialog"
create button "Done"
set the script of it to "on mouseUp" & return & "close this stack" & return & "end mouseUp"
put "set up"
modal stack "Dialog"
put "closed"`);
  const file = fileURLToPath(url.replace(/#.*/, ""));
  writeFileSync(
    file,
    readFileSync(file, "utf8").replace(
      "<head>",
      `<head><script>
    window.xtNativeApp = { key: "k", menus: "" };
    window.ipc = { postMessage() {} };
    window.opened = [];
    const open = window.open.bind(window);
    window.open = (...args) => { const w = open(...args); opened.push(w); return w; };
  </script>`,
    ),
  );
  const page = await browser.open(url);
  await waitForMessage(page, "set up");
  const win = (title) => `opened.find((w) => !w.closed && w.document.title === ${JSON.stringify(title)})`;
  const inert = (title) => `${win(title)}?.document.querySelector("body > div").inert`;
  await page.waitFor(`${win("Dialog")} && ${inert("Main")} === true`, { what: "Main to wait for the modal stack" });
  assert.equal(await page.eval(inert("Dialog")), false);
  assert.equal(await page.eval(inert("Untitled")), true);
  // Closing the modal stack lets the script go on, and the others work again.
  await page.eval(`${win("Dialog")}.document.querySelector(".xt-button").click()`);
  await waitForMessage(page, "closed");
  await page.waitFor(`${inert("Main")} === false`, { what: "Main to work again" });
  assert.equal(await page.eval(inert("Untitled")), false);
  // `answer` shows in the window of the stack in front, Main.
  await page.eval(`${win("Main")}.focus()`);
  await page.eval(`${win("Main")}.document.querySelector(".xt-button").click()`);
  await page.waitFor(`${win("Main")}.document.querySelector("dialog[open]")`, { what: "the answer dialog in Main's window" });
  assert.equal(await page.eval(`document.querySelectorAll("dialog[open]").length`), 0);
  assert.equal(await page.eval(inert("Untitled")), true);
  await page.eval(`[...${win("Main")}.document.querySelectorAll("dialog[open] button")].find((b) => b.textContent === "Yes").click()`);
  await page.waitFor(`${win("Main")}.document.querySelector(".xt-button").textContent === "Yes"`, { what: "the answer to reach the script" });
  assert.equal(await page.eval(inert("Untitled")), false);
});

test("with every stack in a window of its own, the page still measures text", { skip }, async () => {
  // MSR-1, STA-19: the page's own screen is hidden then, and text in a
  // hidden box has no width; the Tools palette's columns are measured so.
  const url = autorunPage(`create stack "M"
go stack "M"
create button "B"
set the label of button "B" to "A label of some length"
wait 2 ticks
put measureText("A label of some length", button "B") && the formattedWidth of button "B"`);
  const file = fileURLToPath(url.replace(/#.*/, ""));
  writeFileSync(
    file,
    readFileSync(file, "utf8").replace(
      "<head>",
      `<head><script>
    window.xtNativeApp = { key: "k", menus: "", windows: true };
    window.ipc = { postMessage(text) {
      let req;
      try { req = JSON.parse(text); } catch { return; }
      if (req.op === "window") queueMicrotask(() => xtNative.reply(req.id, { ok: true, value: {
        x: 0, y: 0, frame: "0,0,0,0", screens: [{ rect: "0,0,1400,900", working: "0,25,1400,860", scale: 2 }],
      } }));
    } };
  </script>`,
    ),
  );
  const page = await browser.open(url);
  await page.waitFor(`(window.xtUi?.puts ?? []).length > 0`, { what: "the sizes" });
  assert.equal(await page.eval(`getComputedStyle(document.querySelector(".card-section")).display`), "none");
  const [text, button] = (await messages(page)).at(-1).split(" ").map(Number);
  assert.ok(text > 80, `the text's width: ${text}`);
  assert.ok(button > text, `the button's width: ${button}`);
});

test("an IDE built with --one-window keeps the stacks in its one window", { skip }, async () => {
  // STA-23: the same app that could make the windows (windows: true), but
  // the IDE was built to keep every stack in its page, as the browser does.
  const file = join(dir, `ide${++count}.html`);
  writeFileSync(
    file,
    pageHtml.replace(
      "<head>",
      `<head><script>
    window.XT_ONE_WINDOW = true;
    window.xtNativeApp = { key: "k", menus: "", windows: true };
    window.sent = [];
    window.ipc = { postMessage(text) {
      let req;
      try { req = JSON.parse(text); } catch { return; }
      sent.push(req);
      if (req.op === "window") queueMicrotask(() => xtNative.reply(req.id, { ok: true, value: {
        x: 0, y: 0, frame: "0,0,0,0", screens: [{ rect: "0,0,1400,900", working: "0,25,1400,860", scale: 2 }],
      } }));
    } };
  </script>`,
    ),
  );
  const page = await browser.open(pathToFileURL(file).href);
  await page.waitFor(`[...document.querySelectorAll(".xt-title")].some((t) => t.textContent === "Tour")`, { what: "the Tour in the page" });
  assert.ok(!(await page.eval(`sent.some((m) => m.op === "stackWindow")`)), "no stack has a window of its own");
  // IDE-3: the window holds the stacks, so it is never hidden.
  assert.ok(!(await page.eval(`sent.some((m) => m.op === "engineWindow")`)), "the window stays");
  // STA-24: no web view menu (Reload would start the whole page over).
  const menu = `(() => { const e = new MouseEvent("contextmenu", { bubbles: true, cancelable: true }); document.querySelector(".xt-card").dispatchEvent(e); return e.defaultPrevented; })()`;
  assert.equal(await page.eval(menu), true);
});

test("in the Mac app, the print dialog opens on the stack's own window", { skip }, async () => {
  // PRN-7: the pages are drawn in that window, and the app is asked by its
  // number; `window.print()` does nothing in the app's web view.
  const address = autorunPage(`set the rect of this stack to 100,100,300,200
create button "Go"
set the script of button "Go" to "on mouseUp; print this card; put quote & the result & quote; end mouseUp"
put "ready"
`);
  const file = fileURLToPath(address.replace("#autorun", ""));
  writeFileSync(
    file,
    readFileSync(file, "utf8").replace(
      "<head>",
      `<head><script>
    window.xtNativeApp = { key: "k", menus: "", windows: true };
    window.sent = [];
    window.ipc = { postMessage(text) {
      let req;
      try { req = JSON.parse(text); } catch { return; }
      sent.push(req);
      if (req.op === "print") queueMicrotask(() => xtNative.reply(req.id, { ok: true, value: true }));
      if (req.op === "window") queueMicrotask(() => xtNative.reply(req.id, { ok: true, value: {
        x: 0, y: 0, frame: "0,0,0,0", screens: [{ rect: "0,0,1400,900", working: "0,25,1400,860", scale: 2 }],
      } }));
    } };
    { const open = window.open; window.opened = []; window.open = (...a) => { const w = open.apply(window, a); opened.push(w); return w; }; }
  </script>`,
    ),
  );
  const page = await browser.open(address);
  await waitForMessage(page, "ready");
  const button = `opened.map((w) => w.document.querySelector(".xt-card [data-ref^='button']")).find(Boolean)`;
  await page.waitFor(`!!${button}`, { what: "the button in the stack's window" });
  await page.eval(`{ const b = ${button}; const V = b.ownerDocument.defaultView; for (const t of ["pointerdown", "mousedown", "pointerup", "mouseup", "click"]) b.dispatchEvent(new (t.startsWith("p") ? V.PointerEvent : V.MouseEvent)(t, { bubbles: true, button: 0, pointerId: 1 })); }`);
  await waitForMessage(page, '""');
  const asked = JSON.parse(await page.eval(`JSON.stringify(sent.filter((m) => m.op === "print").map((m) => m.seq))`));
  assert.equal(asked.length, 1);
  assert.equal(typeof asked[0], "number");
  assert.equal(await page.eval(`opened.filter((w) => w.document.getElementById("xt-print")?.querySelector(".xt-print-card .xt-button")).length`), 1);
  assert.equal(await page.eval(`!!document.getElementById("xt-print")`), false, "not in the engine's own window");
});

test("in the native IDE, the Tour's window replaces the first stack's, which stays closed", { skip }, async () => {
  // STA-15, STA-19: the development page opens the Tour and closes the
  // engine's first stack; that window's focus, reported after it closed,
  // must not open the stack again (it once did, back and forth with the
  // Tour's window).
  const file = join(dir, `ide${++count}.html`);
  writeFileSync(
    file,
    pageHtml.replace(
      "<head>",
      `<head><script>
    window.xtNativeApp = { key: "k", menus: "", windows: true };
    window.sent = [];
    window.ipc = { postMessage(text) {
      let req;
      try { req = JSON.parse(text); } catch { return; }
      sent.push(req);
      if (req.op === "window") queueMicrotask(() => xtNative.reply(req.id, { ok: true, value: {
        x: 0, y: 0, frame: "0,0,0,0", screens: [{ rect: "0,0,1400,900", working: "0,25,1400,860", scale: 2 }],
      } }));
    } };
  </script>`,
    ),
  );
  const page = await browser.open(pathToFileURL(file).href);
  const windows = `sent.filter((m) => m.op === "stackWindow" || m.op === "closeStackWindow").map((m) => m.op + " " + (m.title ?? m.seq))`;
  await page.waitFor(`${windows}.includes("stackWindow Tour")`, { what: "the Tour's window" });
  // Long enough for a late focus to have done its harm.
  await new Promise((r) => setTimeout(r, 1500));
  const told = await page.eval(windows);
  assert.deepEqual(told.filter((t) => /Untitled|closeStackWindow/.test(t)), ["stackWindow Untitled", "closeStackWindow 1"]);
  assert.equal(told.filter((t) => t === "stackWindow Tour").length, 1);
  // IDE-3: this window, the Console, is hidden, and its close box only
  // hides it; Tools > Console (xtShowConsole) shows it again.
  const engine = `JSON.stringify(sent.filter((m) => m.op === "engineWindow").map((m) => [m.visible, m.closeHides]))`;
  assert.equal(await page.eval(engine), "[[false,true]]");
  await page.eval("xtShowConsole()");
  assert.equal(await page.eval(engine), "[[false,true],[true,true]]");
});

test("a stack opens with its title bar below the top of the screen, and may go anywhere after", { skip }, async () => {
  // WIN-41
  const page = await pageWith(`create stack "High"
set the rect of stack "High" to 60,-200,360,0
palette stack "High"
create button "Up"
set the script of button "Up" to "on mouseUp" & return & "set the top of stack " & quote & "High" & quote & " to -61" & return & "end mouseUp"
put "made"`);
  const place = `(() => { const w = [...document.querySelectorAll(".xt-window")].find((w) => /High/.test(w.textContent));
    const s = w.parentElement.getBoundingClientRect(), r = w.getBoundingClientRect(); return [Math.round(r.top - s.top), Math.round(r.left - s.left)].join(); })()`;
  assert.equal(await page.eval(place), "0,59");
  // The Console says so, once.
  const told = async () => (await consoleLines(page)).filter((line) => line.includes("working screenRect"));
  assert.deepEqual(await told(), [
    'Warning: Stack "High" would open with its top above the top of the working screenRect: its rect was changed from 60,-200,360,0 to 60,21,360,221',
  ]);
  await page.click('[data-name="Up"]');
  // Its title bar is 20 pixels, and its edge 1.
  await page.waitFor(`${place} === "-82,59"`, { what: "the script to put it higher" }).catch(async (e) => {
    throw new Error(`${e.message}; it is at ${await page.eval(place)}`);
  });
  assert.equal((await told()).length, 1);
  // IDE-19: with File > Show Warnings off, the Console shows none.
  await page.eval(`(xtShowWarnings(false), xtUi.warn({ message: "quiet" }), xtShowWarnings(true), xtUi.warn({ message: "loud" }))`);
  const lines = (await consoleLines(page)).filter((line) => /quiet|loud/.test(line));
  assert.deepEqual(lines, ["Warning: loud"]);
});

test("in a native app that makes the windows, the page tells it each window's kind, and the backdrop gets one", { skip }, async () => {
  // STA-16, STA-17, BDR-1. The stand-in app makes the windows itself
  // (windows: true, as on macOS): the page sends what each is, and hears of
  // close boxes and moves from the app.
  const url = autorunPage(`create stack "Main"
set the rect of stack "Main" to 100,120,400,320
set the script of stack "Main" to "on closeStackRequest" & return & "end closeStackRequest"
go stack "Main"
create stack "Tools"
set the rect of stack "Tools" to 500,120,700,220
set the script of stack "Tools" to "on resizeStack" & return & "set the rect of me to 500,120,700,220" & return & "put the effective rect of me" & return & "end resizeStack"
palette stack "Tools"
create stack "Other"
set the rect of stack "Other" to 150,400,350,500
set the resizable of stack "Other" to false
set the minWidth of stack "Main" to 250
set the maxHeight of stack "Main" to 600
go stack "Other"
set the backdrop to "0,0,0"
put "set up"`);
  const file = fileURLToPath(url.replace(/#.*/, ""));
  writeFileSync(
    file,
    readFileSync(file, "utf8").replace(
      "<head>",
      `<head><script>
    window.xtNativeApp = { key: "k", menus: "", windows: true };
    window.sent = [];
    window.ipc = { postMessage(text) {
      let req;
      try { req = JSON.parse(text); } catch { return; }
      sent.push(req);
      if (req.op === "window") queueMicrotask(() => xtNative.reply(req.id, { ok: true, value: {
        x: 0, y: 0, frame: "0,28,0,0", screens: [{ rect: "0,0,1400,900", working: "0,25,1400,860", scale: 2 }],
      } }));
    } };
    window.opened = [];
    const open = window.open.bind(window);
    window.open = (...args) => { const w = open(...args); opened.push(w); return w; };
  </script>`,
    ),
  );
  const page = await browser.open(url);
  await waitForMessage(page, "set up");
  const told = (title) => `sent.findLast((m) => m.op === "stackWindow" && m.title === ${JSON.stringify(title)})`;
  await page.waitFor(`${told("Tools")} && ${told("Main")}`, { what: "the app to hear of the windows" });
  assert.equal(await page.eval(`${told("Tools")}.kind`), "palette");
  assert.equal(await page.eval(`${told("Main")}.kind`), "normal");
  assert.equal(await page.eval(`${told("Main")}.content`), "100,120,300,200");
  // WIN-20: the system resizes within the stack's limits, or not at all.
  await page.waitFor(`${told("Other")}`, { what: "Other's window" });
  assert.equal(await page.eval(`${told("Main")}.resizable`), true);
  assert.equal(await page.eval(`${told("Main")}.limits`), "250,0,0,600");
  assert.equal(await page.eval(`${told("Other")}.resizable`), false);
  // The stand-in screen isn't shown: every stack has a window.
  assert.equal(await page.eval(`getComputedStyle(document.querySelector(".card-section")).display`), "none");
  // The backdrop: its own window, under the menu bar, which the app keeps behind.
  await page.waitFor(`sent.some((m) => m.op === "stackWindow" && m.kind === "backdrop")`, { what: "the backdrop's window" });
  assert.equal(await page.eval(`sent.findLast((m) => m.kind === "backdrop").content`), "0,25,1400,875");
  // The person moves Main's window: the stack follows.
  const seq = (title) => `${told(title)}.seq`;
  await page.eval(`xtNative.windowMoved(${await page.eval(seq("Main"))}, "130,150,300,200")`);
  await page.eval(`xtNative.windowFocused(${await page.eval(seq("Other"))})`);
  await page.waitFor(`${told("Main")}.content === "130,150,300,200"`, { what: "Main to move" });
  // A fast drag reports many sizes; the stack ends at the last one, and the
  // engine needn't work out every step (GEO-1).
  await page.eval(`for (let w = 301; w <= 340; w++) xtNative.windowMoved(${await page.eval(seq("Main"))}, "130,150," + w + ",200")`);
  await page.waitFor(`${told("Main")}.content === "130,150,340,200"`, { what: "Main to take the last size" });
  // The app sends each size as a script of its own, faster than a stack may
  // answer them: those that wait are skipped, not worked out in turn.
  const sizes = `sent.filter((m) => m.op === "stackWindow" && m.title === "Main").length`;
  const sizesBefore = await page.eval(sizes);
  await page.eval(`(() => { const { port1, port2 } = new MessageChannel(); port1.onmessage = ({ data: w }) => xtNative.windowMoved(${await page.eval(seq("Main"))}, "130,150," + w + ",200"); for (let w = 341; w <= 380; w++) port2.postMessage(w); })()`);
  await page.waitFor(`${told("Main")}.content === "130,150,380,200"`, { what: "Main to take the last of many sizes" });
  const answered = (await page.eval(sizes)) - sizesBefore;
  assert.ok(answered <= 10, `40 sizes were worked out in ${answered} steps`);
  // A stack that puts its size back on a resize (the Tools palette fitting
  // itself to its tools) tells the app again, though it told it that size
  // before.
  const toolsSent = `sent.filter((m) => m.op === "stackWindow" && m.title === "Tools").length`;
  const before = await page.eval(toolsSent);
  await page.eval(`xtNative.windowMoved(${await page.eval(seq("Tools"))}, "500,120,260,180")`);
  await page.waitFor(`${toolsSent} > ${before} && ${told("Tools")}.content === "500,120,200,100"`, { what: "Tools to put its size back" });
  // WIN-16: its effective rect has the app's title bar above it.
  await waitForMessage(page, "500,92,700,220");
  // STA-24: no web view menu over a stack in its own window.
  const menu = `(() => { const w = opened.find((w) => !w.closed && w.document.title === "Main"); const e = new w.MouseEvent("contextmenu", { bubbles: true, cancelable: true }); w.document.querySelector(".xt-card").dispatchEvent(e); return e.defaultPrevented; })()`;
  assert.equal(await page.eval(menu), true);
  // A close box only asks: Main's script keeps it open; Other closes.
  await page.eval(`xtNative.windowCloseAsked(${await page.eval(seq("Main"))})`);
  await page.eval(`xtNative.windowCloseAsked(${await page.eval(seq("Other"))})`);
  const other = await page.eval(seq("Other"));
  await page.waitFor(`sent.some((m) => m.op === "closeStackWindow" && m.seq === ${other})`, { what: "Other's window to close" });
  const main = await page.eval(seq("Main"));
  assert.ok(!(await page.eval(`sent.some((m) => m.op === "closeStackWindow" && m.seq === ${main})`)), "Main's window stays");
});

test("in a native app, a fullscreen stack's window covers the screen it is on, and Escape gives it back", { skip }, async () => {
  // WIN-53. The stand-in app only notes what it is asked.
  const url = autorunPage(`create stack "Show"
set the rect of stack "Show" to 1500,120,1800,320
set the script of stack "Show" to "on resizeStack w, h" & return & "put w & comma & h" & return & "end resizeStack"
go stack "Show"
wait 200 milliseconds with messages
set the fullscreen of stack "Show" to true
put the rect of stack "Show"`);
  const file = fileURLToPath(url.replace(/#.*/, ""));
  writeFileSync(
    file,
    readFileSync(file, "utf8").replace(
      "<head>",
      `<head><script>
    window.xtNativeApp = { key: "k", menus: "", windows: true };
    window.sent = [];
    window.ipc = { postMessage(text) {
      let req;
      try { req = JSON.parse(text); } catch { return; }
      sent.push(req);
      if (req.op === "window") queueMicrotask(() => xtNative.reply(req.id, { ok: true, value: {
        x: 0, y: 0, frame: "0,28,0,0", screens: [{ rect: "0,0,1400,900", working: "0,25,1400,860", scale: 2 }, { rect: "1400,0,2400,800", scale: 1 }],
      } }));
    } };
    window.opened = [];
    const open = window.open.bind(window);
    window.open = (...args) => { const w = open(...args); opened.push(w); return w; };
  </script>`,
    ),
  );
  const page = await browser.open(url);
  await waitForMessage(page, "1400,0,2400,800");
  assert.ok((await messages(page)).includes("1000,800"), "resizeStack has the second screen's size");
  const told = `sent.findLast((m) => m.op === "stackWindow" && m.title === "Show")`;
  await page.waitFor(`${told}.kind === "fullscreen"`, { what: "the app to be asked" });
  assert.equal(await page.eval(`${told}.content`), "1400,0,1000,800");
  // A place the app reports on the way doesn't move the stack.
  await page.eval(`xtNative.windowMoved(${told}.seq, "1400,0,700,500")`);
  await page.eval(`opened.at(-1).document.body.dispatchEvent(new (opened.at(-1).KeyboardEvent)("keydown", { key: "Escape", code: "Escape", bubbles: true }))`);
  await page.waitFor(`${told}.kind === "normal"`, { what: "an ordinary window again" });
  assert.equal(await page.eval(`${told}.content`), "1500,120,300,200");
});

test("in a native app, a palette's window is asked for as a panel, and its title bar is the app's for palettes", { skip }, async () => {
  // STA-30: only a window the app makes a panel can have the slim bar, so a
  // stack already in an ordinary window gets another one as a palette.
  const url = autorunPage(`create stack "Main"
set the rect of stack "Main" to 100,120,400,320
go stack "Main"
create stack "Pal"
set the rect of stack "Pal" to 500,120,700,220
palette stack "Pal"
create stack "Later"
set the rect of stack "Later" to 150,400,350,500
go stack "Later"
wait 500 milliseconds with messages
put the effective rect of stack "Pal"
put the effective rect of stack "Later"
palette stack "Later"
wait 500 milliseconds with messages
toplevel stack "Later"
wait 300 milliseconds with messages
put "done"`);
  const file = fileURLToPath(url.replace(/#.*/, ""));
  writeFileSync(
    file,
    readFileSync(file, "utf8").replace(
      "<head>",
      `<head><script>
    window.xtNativeApp = { key: "k", menus: "", windows: true };
    window.sent = [];
    window.panels = 0;
    window.ipc = { postMessage(text) {
      if (text === "panel") panels++;
      let req;
      try { req = JSON.parse(text); } catch { return; }
      sent.push(req);
      if (req.op === "window") queueMicrotask(() => xtNative.reply(req.id, { ok: true, value: {
        x: 0, y: 0, frame: "0,28,0,0", paletteFrame: "0,19,0,0", screens: [{ rect: "0,0,1400,900", working: "0,25,1400,860", scale: 2 }],
      } }));
    } };
  </script>`,
    ),
  );
  const page = await browser.open(url);
  await waitForMessage(page, "done");
  await waitForMessage(page, "500,101,700,220");
  await waitForMessage(page, "150,372,350,500");
  // One for each window that was a palette: Pal's, Later's second one, and
  // the Message Box's, which `put` shows.
  const palettes = await page.eval(`new Set(sent.filter((m) => m.op === "stackWindow" && m.kind === "palette").map((m) => m.seq)).size`);
  assert.equal(await page.eval("panels"), palettes);
  const windows = JSON.parse(await page.eval(`JSON.stringify(sent.filter((m) => m.op === "stackWindow" && m.title === "Later").map((m) => [m.seq, m.kind]))`));
  const [first, last] = [windows[0][0], windows.at(-1)[0]];
  assert.deepEqual(windows[0], [first, "normal"]);
  assert.notEqual(last, first);
  assert.ok(windows.some(([seq, kind]) => seq === last && kind === "palette"), "another window as a palette");
  assert.ok(await page.eval(`sent.some((m) => m.op === "closeStackWindow" && m.seq === ${first})`), "its ordinary window closes");
  // And back: the same window, with the ordinary bar.
  assert.deepEqual(windows.at(-1), [last, "normal"]);
});

test("in a native app, a stack shown as a menu has a window of its own", { skip }, async () => {
  // MNU-28, MNU-29, STA-17: with no title bar, closed by a press elsewhere.
  const url = autorunPage(`create stack "Picks"
set the rect of this stack to 0,0,80,60
set the tearOff of this stack to true
create button "One"
set the rect of button "One" to 0,0,80,30
close stack "Picks"
create stack "Main"
set the rect of stack "Main" to 100,120,400,320
create button "Pick"
set the rect of button "Pick" to 10,10,100,30
set the style of button "Pick" to "menu"
set the menuName of button "Pick" to "Picks"
set the script of button "Pick" to "on menuPick x; put picked && x; end menuPick"
go stack "Main"
put "set up"`);
  const file = fileURLToPath(url.replace(/#.*/, ""));
  writeFileSync(
    file,
    readFileSync(file, "utf8").replace(
      "<head>",
      `<head><script>
    window.xtNativeApp = { key: "k", menus: "", windows: true };
    window.sent = [];
    window.ipc = { postMessage(text) {
      let req;
      try { req = JSON.parse(text); } catch { return; }
      sent.push(req);
      if (req.op === "window") queueMicrotask(() => xtNative.reply(req.id, { ok: true, value: {
        x: 0, y: 0, frame: "0,28,0,0", screens: [{ rect: "0,0,1400,900", working: "0,25,1400,860", scale: 2 }],
      } }));
    } };
    window.opened = [];
    const open = window.open.bind(window);
    window.open = (...args) => { const w = open(...args); opened.push(w); return w; };
    // A press and release on a part, or from one screen point to another.
    window.press = (title, selector, dx = 0, dy = 0) => {
      const w = opened.findLast((w) => !w.closed && w.document.title === title);
      const el = w.document.querySelector(selector);
      el.setPointerCapture = () => {};
      const send = (type, x, y, K = w.PointerEvent) =>
        el.dispatchEvent(new K(type, { bubbles: true, cancelable: true, button: 0, pointerId: 1, screenX: x, screenY: y }));
      send("pointerdown", 0, 0);
      if (dx || dy) { send("pointermove", dx / 2, dy / 2); send("pointermove", dx, dy); }
      send("pointerup", dx, dy);
      send("click", dx, dy, w.MouseEvent);
    };
  </script>`,
    ),
  );
  const page = await browser.open(url);
  await waitForMessage(page, "set up");
  const told = (title) => `sent.findLast((m) => m.op === "stackWindow" && m.title === ${JSON.stringify(title)})`;
  await page.waitFor(told("Main"), { what: "Main's window" });
  const count = `sent.filter((m) => m.op === "closeStackWindow").length`;
  const shown = async () => {
    await page.eval(`press("Main", '[data-name="Pick"]')`);
    await page.waitFor(`opened.some((w) => !w.closed && w.document.title === "Picks" && w.document.querySelector(".xt-tear-off"))`, { what: "the menu" });
  };
  await shown();
  // Below the button, with room for the strip it is torn off by.
  assert.equal(await page.eval(`${told("Picks")}.kind`), "menu");
  assert.equal(await page.eval(`${told("Picks")}.content`), "110,152,80,70");
  await page.eval(`press("Picks", '[data-name="One"]')`);
  await waitForMessage(page, "picked One");
  await page.waitFor(`${count} === 1`, { what: "the menu to close" });
  // A press on the button closes its menu, and doesn't open it again.
  await shown();
  await page.eval(`press("Main", '[data-name="Pick"]')`);
  await page.waitFor(`${count} === 2`, { what: "the press to close the menu" });
  await page.eval(`new Promise((done) => setTimeout(done, 400))`);
  assert.equal(await page.eval(`opened.filter((w) => !w.closed && w.document.title === "Picks").length`), 0);
  // Dragged by its strip, its window follows, and stays as a palette.
  await shown();
  await page.eval(`press("Picks", ".xt-titlebar", 200, 50)`);
  await page.waitFor(`${told("Picks")}.kind === "palette"`, { what: "the palette" });
  assert.equal(await page.eval(`${told("Picks")}.content`), "310,212,80,60");
  await page.eval(`press("Picks", '[data-name="One"]')`);
  await page.waitFor(`window.xtUi.puts.filter((p) => p === "picked One").length === 2`, { what: "the palette's choice" });
});

test("a small field shows no scrollbar it doesn't have, and its text still scrolls (SCL-1)", { skip }, async () => {
  const page = await pageWith(`create field "Small"
set the rect of field "Small" to 20, 20, 120, 36
set the text of field "Small" to "a line much too long for a field so small"
create field "Bar"
set the rect of field "Bar" to 20, 60, 120, 120
set the vScrollbar of field "Bar" to true`);
  const bars = (name) => page.eval(`(() => { const e = document.querySelector('[data-name="${name}"]'); const c = getComputedStyle(e); return Math.round(e.offsetWidth - e.clientWidth - parseFloat(c.borderLeftWidth) - parseFloat(c.borderRightWidth)); })()`);
  assert.equal(await bars("Small"), 0);
  assert.ok((await bars("Bar")) > 0, "a field with a scrollbar shows it");
  assert.ok(await page.eval(`(() => { const e = document.querySelector('[data-name="Small"]'); e.scrollTop = 10; return e.scrollTop > 0; })()`), "its text scrolls");
});

test("a scrollbar, a scale, and a progress bar look different, and go the way their shape does (SCB-1, SCB-2)", { skip }, async () => {
  const page = await pageWith(`create scrollbar "Bar"
set the rect of scrollbar "Bar" to 20, 20, 220, 40
create scrollbar "Scale"
set the style of scrollbar "Scale" to "scale"
set the rect of scrollbar "Scale" to 20, 60, 220, 80
create scrollbar "Done"
set the style of scrollbar "Done" to "progress"
set the rect of scrollbar "Done" to 20, 100, 220, 120
set the thumbPosition of scrollbar "Done" to 40
create scrollbar "Up"
set the rect of scrollbar "Up" to 240, 20, 260, 200
hide message box`);
  await page.waitFor(`!!document.querySelector('[data-name="Up"]')`, { what: "the scrollbars" });
  const look = (name) =>
    page.eval(`(() => { const el = document.querySelector('[data-name="${name}"]');
      return [el.classList.contains("xt-sb-scrollbar"), el.classList.contains("xt-sb-scale"), el.classList.contains("xt-sb-progress"), el.classList.contains("xt-vertical"), el.style.getPropertyValue("--xt-thumb")].join(" "); })()`);
  // A wide one is horizontal; a scrollbar's thumb is long, a scale's round, a progress bar has none.
  assert.equal(await look("Bar"), "true false false false 40px");
  assert.equal(await look("Scale"), "false true false false 18px");
  assert.equal(await look("Done"), "false false true false 0px");
  assert.equal(await look("Up"), "true false false true 36px");
  if (process.env.XT_SHOT) {
    const { data } = await page.send("Page.captureScreenshot", { format: "png" });
    writeFileSync(`${process.env.XT_SHOT}-scrollbars.png`, Buffer.from(data, "base64"));
  }
  // A progress bar isn't moved by the pointer.
  await page.drag('[data-name="Done"]', 80, 0);
  assert.equal(await page.eval(`document.querySelector('[data-name="Done"]').value`), "40");
});

test("a scrollbar's thumb has its size, and clicks and keys go by its steps (SCB-3 to SCB-5)", { skip }, async () => {
  const page = await pageWith(`create scrollbar "Bar"
set the rect of scrollbar "Bar" to 20, 20, 220, 36
set the thumbSize of scrollbar "Bar" to 50
set the pageInc of scrollbar "Bar" to 20
set the lineInc of scrollbar "Bar" to 3
set the script of scrollbar "Bar" to "on scrollbarDrag pValue; put pValue & space after field 1; end scrollbarDrag;on scrollbarPageInc pValue; put quote & pValue & quote & space after field 1; end scrollbarPageInc"
create field "Shown"
set the rect of field 1 to 260, 20, 460, 44
create scrollbar "Scale"
set the style of scrollbar "Scale" to "scale"
set the rect of scrollbar "Scale" to 20, 60, 220, 96
set the numberFormat of scrollbar "Scale" to "0.0"
set the thumbPosition of scrollbar "Scale" to 40
set the showValue of scrollbar "Scale" to true
hide message box`);
  const bar = `document.querySelector('[data-name="Bar"]')`;
  const shown = `document.querySelector('[data-name="Shown"]')`;
  await page.waitFor(bar, { what: "the scrollbar" });
  // Half the range is half the length, and leaves half for the thumb's place.
  assert.equal(await page.eval(`getComputedStyle(${bar}).getPropertyValue("--xt-thumb")`), "100px");
  assert.equal(await page.eval(`${bar}.max`), "50");
  // A press past the thumb goes one page, not to the pointer.
  const box = JSON.parse(await page.eval(`JSON.stringify(${bar}.getBoundingClientRect())`));
  const at = { x: box.right - 6, y: box.top + box.height / 2, button: "left", clickCount: 1 };
  await page.send("Input.dispatchMouseEvent", { type: "mousePressed", ...at });
  await page.send("Input.dispatchMouseEvent", { type: "mouseReleased", ...at });
  const text = `(${shown}.value ?? ${shown}.textContent).trim()`;
  await page.waitFor(`${text} === '"20"'`, { what: "scrollbarPageInc" });
  for (const [key, code] of [["ArrowRight", 39], ["PageUp", 33]]) {
    await page.send("Input.dispatchKeyEvent", { type: "keyDown", key, code: key, windowsVirtualKeyCode: code });
    await page.send("Input.dispatchKeyEvent", { type: "keyUp", key, code: key, windowsVirtualKeyCode: code });
  }
  // Nothing handles these steps' own messages, so scrollbarDrag is sent.
  await page.waitFor(`${text} === '"20" 23 3'`, { what: "scrollbarDrag for the keys" });
  assert.equal(await page.eval(`document.querySelector('[data-name="Scale"]').dataset.shows`), "40.0");
  if (process.env.XT_SHOT) {
    const { data } = await page.send("Page.captureScreenshot", { format: "png" });
    writeFileSync(`${process.env.XT_SHOT}-thumbs.png`, Buffer.from(data, "base64"));
  }
});

test("a scale that runs backwards has its startValue at the top, and is dragged and stepped (SCB-6)", { skip }, async () => {
  const page = await pageWith(`create scrollbar "Back"
set the style of scrollbar "Back" to "scale"
set the rect of scrollbar "Back" to 20, 20, 44, 238
set the startValue of scrollbar "Back" to 100
set the endValue of scrollbar "Back" to 0
set the thumbPosition of scrollbar "Back" to 100
set the script of scrollbar "Back" to "on scrollbarDrag pValue; put pValue into field 1; end scrollbarDrag"
create field "Shown"
set the rect of field 1 to 160, 20, 220, 44
hide message box`);
  const shown = `(document.querySelector('[data-name="Shown"]').value ?? document.querySelector('[data-name="Shown"]').textContent)`;
  const at = await page.eval(`(() => { const r = document.querySelector('[data-name="Back"]').getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + 9 }; })()`);
  const mouse = (type, y, more = {}) => page.send("Input.dispatchMouseEvent", { type, x: at.x, y, button: "left", clickCount: 1, ...more });
  // The thumb is at the top, and 200 pixels of travel are 100 values.
  await mouse("mousePressed", at.y);
  await mouse("mouseMoved", at.y + 60, { buttons: 1 });
  await mouse("mouseReleased", at.y + 60);
  await page.waitFor(`${shown} === "70"`, { what: "the value 60 pixels down" });
  await page.key("ArrowDown");
  await page.waitFor(`Number(${shown}) < 70`, { what: "a step toward the endValue" });
  await page.key("End");
  await page.waitFor(`${shown} === "0"`, { what: "the endValue" });
  await page.key("Home");
  await page.waitFor(`${shown} === "100"`, { what: "the startValue" });
});

test("an upright scale and progress bar fill from the bottom, in its hiliteColor, or not at all (SCB-7)", { skip }, async () => {
  const page = await pageWith(`repeat for each item n in "Up,Plain,Flat,Done"
  create scrollbar n
  set the style of scrollbar n to "scale"
  set the thumbPosition of scrollbar n to 25
  set the hiliteColor of scrollbar n to "#ff0000"
  set the focusColor of scrollbar n to "#00ff00"
end repeat
set the rect of scrollbar "Up" to 20, 20, 44, 238
set the rect of scrollbar "Plain" to 60, 20, 84, 238
set the filled of scrollbar "Plain" to false
set the style of scrollbar "Done" to "progress"
set the rect of scrollbar "Done" to 340, 20, 364, 238
set the rect of scrollbar "Flat" to 100, 20, 318, 44
hide message box`);
  await page.waitFor(`document.querySelector('[data-name="Flat"]')`, { what: "the scales" });
  // The colors on each track, beside the thumb, as they are drawn.
  const { data } = await page.send("Page.captureScreenshot", { format: "png" });
  const colors = await page.eval(`(async () => {
    const img = new Image(); img.src = "data:image/png;base64,${data}"; await img.decode();
    const c = Object.assign(document.createElement("canvas"), { width: img.width, height: img.height });
    const g = c.getContext("2d"); g.drawImage(img, 0, 0);
    const k = img.width / innerWidth;
    const red = (x, y) => { const [r, gr, b] = g.getImageData(Math.round(x * k), Math.round(y * k), 1, 1).data; return r > 200 && gr < 80 && b < 80; };
    const out = {};
    for (const n of ["Up", "Plain", "Flat", "Done"]) {
      const r = document.querySelector('[data-name="' + n + '"]').getBoundingClientRect();
      const [cx, cy] = [r.left + r.width / 2, r.top + r.height / 2];
      out[n] = n === "Flat" ? [red(r.left + 20, cy), red(r.right - 20, cy)] : [red(cx, r.top + 20), red(cx, r.bottom - 20)];
    }
    return JSON.stringify(out);
  })()`);
  // The first of each pair is at the top or left, the other at the far end.
  assert.deepEqual(JSON.parse(colors), { Up: [false, true], Plain: [false, false], Flat: [true, false], Done: [false, true] });
  const ring = `getComputedStyle(document.querySelector('[data-name="Up"]')).getPropertyValue("--xt-ring")`;
  assert.match(await page.eval(ring), /^#00ff00$/i);
});

test("the Inspector: a click after typing counts, Tab goes to the next value, and another object's values show (IDE-31)", { skip }, async () => {
  const page = await pageWith(`create button "B"
set the rect of button "B" to 20,20,120,50
create button "P"
set the style of button "P" to "menu"
set the menuMode of button "P" to "pulldown"
set the label of button "P" to "Lab"
set the rect of button "P" to 20,60,120,90
choose pointer tool
select button "B"
xtShowInspector
put "set up"`);
  await waitForMessage(page, "set up");
  const text = (name) => `((e) => e?.value ?? e?.textContent)(document.querySelector('[data-name="${name}"]'))`;
  const row = (label) => page.eval(`[...document.querySelectorAll('[data-name^="n"]')].find((e) => /^n\\d+$/.test(e.dataset.name) && (e.value ?? e.textContent) === "${label}").dataset.name.slice(1)`);
  const into = async (label) => {
    const v = `[data-name="v${await row(label)}"]`;
    await page.eval(`document.querySelector('${v}').scrollIntoView({ block: "center" })`);
    await page.click(v);
  };
  await page.waitFor(`${text("v1")} === "B"`, { what: "the button's name" });
  // The checkbox is pressed while the name is still being typed.
  await into("name");
  await page.eval(`document.execCommand("selectAll")`);
  await page.press("B2");
  await into("showName");
  await page.waitFor(`document.querySelector('[data-name="B2"]')?.textContent === ""`, { what: "renamed, and its name hidden" });
  // Another object: the field typed in shows its name, not the last one's.
  await page.click('[data-name="P"]');
  await page.waitFor(`${text("v1")} === "P"`, { what: "the other button's name" });
  // BTN-24: a pulldown's label goes with showName too.
  await into("showName");
  await page.waitFor(`document.querySelector('[data-name="P"]')?.textContent === ""`, { what: "the menu button's label hidden" });
  await into("rect");
  await page.key("Tab");
  const next = Number(await row("rect")) + 2;
  await page.waitFor(`document.activeElement.dataset.name === "v${next}"`, { what: "the next value that is typed" });
});

test("a slider tells its script as it is dragged, though the card is redrawn", { skip }, async () => {
  // SLD-1, SLD-2
  const page = await pageWith(`create scrollbar "Volume"
set the style of scrollbar "Volume" to "scale"
set the rect of scrollbar "Volume" to 20, 20, 238, 44
set the script of scrollbar "Volume" to "on scrollbarDrag pValue; put pValue into field 1; end scrollbarDrag"
create field "Shown"
set the rect of field 1 to 260, 20, 320, 44
create scrollbar "Tall"
set the style of scrollbar "Tall" to "scale"
set the rect of scrollbar "Tall" to 30, 60, 54, 260
set the thumbPosition of scrollbar "Tall" to 40
create scrollbar "Off"
set the style of scrollbar "Off" to "scale"
set the rect of scrollbar "Off" to 80, 80, 238, 104
set the thumbPosition of scrollbar "Off" to 60
set the enabled of scrollbar "Off" to false
create stack "Night"
set the stackAppearance of this stack to "dark"
set the rect of this stack to 560, 120, 800, 260
create scrollbar "Dim"
set the style of scrollbar "Dim" to "scale"
set the rect of scrollbar "Dim" to 20, 20, 200, 44
set the thumbPosition of scrollbar "Dim" to 70
go stack "Untitled"
hide message box`);
  const slider = `document.querySelector('[data-name="Volume"]')`;
  const shown = `document.querySelector('[data-name="Shown"]')`;
  await page.waitFor(slider, { what: "the slider" });
  // The track's middle is value 50, 100 pixels of travel from the start.
  await page.drag('[data-name="Volume"]', 60, 0);
  await page.waitFor(`(${shown}.value ?? ${shown}.textContent) === "80"`, { what: "the last value" });
  assert.equal(await page.eval(`${slider}.value`), "80");
  // The keys still work, as the focus stays with it through the redraws.
  assert.equal(await page.eval(`document.activeElement.dataset.name`), "Volume");
  await page.send("Input.dispatchKeyEvent", { type: "keyDown", key: "ArrowLeft", code: "ArrowLeft", windowsVirtualKeyCode: 37 });
  await page.send("Input.dispatchKeyEvent", { type: "keyUp", key: "ArrowLeft", code: "ArrowLeft", windowsVirtualKeyCode: 37 });
  await page.waitFor(`(${shown}.value ?? ${shown}.textContent) === "79"`, { what: "a key to move it" });
  if (process.env.XT_SHOT) {
    const { data } = await page.send("Page.captureScreenshot", { format: "png" });
    writeFileSync(`${process.env.XT_SHOT}-sliders.png`, Buffer.from(data, "base64"));
  }
});

test("a script scrolls a field, and hears the person scroll it", { skip }, async () => {
  // SCL-2: the place is kept when the card is drawn again.
  const page = await pageWith(`create stack "Long"
set the rect of this stack to "40,60,240,260"
create button "Go"
set the rect of button "Go" to "10,10,190,40"
set the script of button "Go" to "on mouseUp" & return & "set the scroll of field 1 to 30" & return & "end mouseUp"
create field "F"
set the rect of field "F" to "10,50,190,150"
repeat with i = 1 to 60
  put i & return after field "F"
end repeat
set the script of field "F" to "on scrollbarDrag" & return & "set the label of button 1 to the scroll of me" & return & "end scrollbarDrag"
go stack "Long"`);
  await page.click(".xt-top .xt-button");
  await page.waitFor(`document.querySelector(".xt-top .xt-field").scrollTop === 30`, { what: "the field to scroll" });
  await page.eval(`document.querySelector(".xt-top .xt-field").scrollTop = 80`);
  await page.waitFor(`document.querySelector(".xt-top .xt-button").textContent === "80"`, { what: "the script to hear of it" });
  assert.equal(await page.eval(`document.querySelector(".xt-top .xt-field").scrollTop`), 80);
});

test("the Script Editor's line numbers scroll with the script and line up (IDE-25)", { skip }, async () => {
  const page = await pageWith(`put "on mouseUp" & return into tText
repeat with i = 2 to 79
  put "  put" && i & return after tText
end repeat
put "end mouseUp" & return after tText
set the script of this card to tText
edit the script of this card`);
  const script = `document.querySelector('[data-name="Script"]')`;
  const numbers = `document.querySelector('[data-name="Line Numbers"]')`;
  await page.waitFor(`${numbers} && ${numbers}.querySelectorAll(".xt-list-row").length === 83`, { what: "the numbers" });
  await page.eval(`${script}.scrollTop = 300`);
  await page.waitFor(`${numbers}.scrollTop === ${script}.scrollTop`, { what: "the numbers to follow the scroll" });
  // Each number is beside its line: the same top, padding, border, and
  // line height in pixels, and the same scroll.
  const look = (el) => `(() => { const e = ${el}, c = getComputedStyle(e); return [e.getBoundingClientRect().top, c.paddingTop, c.borderTopWidth, c.lineHeight, e.scrollTop].join(" "); })()`;
  const [a, b] = [await page.eval(look(script)), await page.eval(look(numbers))];
  assert.equal(b, a);
  assert.match(a, / 15px 300$/);
  // At the very end too.
  await page.eval(`${script}.scrollTop = 99999`);
  await page.waitFor(`${script}.scrollTop > 300 && ${numbers}.scrollTop === ${script}.scrollTop`, { what: "the numbers to reach the end" });
  // A click on a number selects that line of the script.
  await page.eval(`${script}.scrollTop = 0`);
  await page.waitFor(`${numbers}.scrollTop === 0`, { what: "the numbers back at the top" });
  await page.click('[data-name="Line Numbers"] [data-line="12"]');
  // SEL-14: it stays selected through the redraws that follow, though the
  // numbers have the focus.
  await page.waitFor(`(() => { const e = ${script}; return e.value.slice(e.selectionStart, e.selectionEnd) === "  put 12"; })()`, { what: "line 12 to be selected" });
});

test("a script scrolls a card in its window", { skip }, async () => {
  // WIN-15: what was below the window is drawn, and clicks are on the card.
  const page = await pageWith(`create stack "Scroller"
set the rect of this stack to "40,60,240,160"
create button "Go"
set the rect of button "Go" to "10,10,190,40"
set the script of button "Go" to "on mouseUp" & return & "set the scroll of card window to 0,60" & return & "end mouseUp"
create button "Far"
set the rect of button "Far" to "20,130,180,160"
set the script of button "Far" to "on mouseUp" & return & "set the label of me to the clickLoc && the effective rect of this stack" & return & "end mouseUp"
go stack "Scroller"`);
  const far = `[...document.querySelectorAll(".xt-top .xt-button")].find((b) => /Far|,/.test(b.textContent))`;
  await page.click(".xt-top .xt-button");
  await page.waitFor(`${far}.offsetTop === 70`, { what: "the card to scroll" });
  await page.eval(`${far}.id = "far"`);
  await page.click("#far");
  await page.waitFor(`${far}.textContent === "100,145 39,29,241,161"`, { what: "the click's place on the card" });
});

test("the page builds a saved stack as a standalone, which runs", { skip }, async () => {
  // STA-2: a standalone, built in the page itself (the File menu's
  // "Download as Standalone" calls this; the Tour test chooses it).
  const page = await pageWith(`create stack "Pocket"
set the rect of this stack to "40,40,300,200"
create button "Go"
set the script of button "Go" to "on mouseUp" & return & "set the label of me to " & quote & "went" & quote & return & "end mouseUp"
save this stack as "pocket.xtstack.html"`);
  const html = await page.eval(`xtStandaloneFor("pocket.xtstack.html")`);
  assert.ok(html.length > 500_000 && !html.includes("__XT_"), "a whole page, every placeholder filled");
  const file = join(dir, "Pocket.html");
  writeFileSync(file, html);
  const app = await browser.open(pathToFileURL(file).href);
  await app.waitFor(`document.title === "Pocket"`, { what: "the stack to open", timeout: 10000 });
  await app.click(".xt-button");
  await app.waitFor(`[...document.querySelectorAll(".xt-button")].some((b) => b.textContent === "went")`, {
    what: "the button's script",
  });
});

test("the Tour's Pictures card shows its classic Mac picture", { skip }, async () => {
  // IMG-22 (maintainer, 2026-12-23): the card's image holds a QuickDraw
  // picture's bytes; the page shows the PNG the engine makes of them. The
  // sun is at 48,14 in it, the sky at 4,4. The page opens the Tour, and its
  // first card's link goes to the Pictures card.
  const file = join(dir, "tour-pict.html");
  writeFileSync(file, pageHtml);
  const page = await browser.open(pathToFileURL(file).href);
  await page.waitFor(`document.querySelector(".xt-top .xt-title")?.textContent === "Tour"`, {
    what: "the Tour to open",
    timeout: 10000,
  });
  await page.eval(`(() => { const a = [...document.querySelectorAll(".xt-top a, .xt-top [data-link], .xt-top span")].find((e) => e.textContent === "Pictures"); if (a) a.dataset.t = "pict"; return !!a; })()`);
  await page.click(`[data-t="pict"]`);
  const sample = `(async () => {
    const img = [...document.querySelectorAll(".xt-top img")].find((i) => i.naturalWidth === 64 && i.naturalHeight === 48);
    if (!img) return "";
    await img.decode();
    const c = document.createElement("canvas");
    c.width = 64;
    c.height = 48;
    const g = c.getContext("2d");
    g.drawImage(img, 0, 0);
    return JSON.stringify([[...g.getImageData(48, 14, 1, 1).data], [...g.getImageData(4, 4, 1, 1).data]]);
  })()`;
  await page.waitFor(`[...document.querySelectorAll(".xt-top img")].some((i) => i.complete && i.naturalWidth === 64 && i.src.startsWith("data:image/png"))`, {
    what: "the classic picture",
  });
  const [sun, sky] = JSON.parse(await page.eval(sample));
  assert.deepEqual(sun, [250, 200, 40, 255]);
  assert.deepEqual(sky, [110, 170, 235, 255]);
});

/** The page with the Tour open, at the card its Welcome card links to. */
async function tourCard(name, { dark = false } = {}) {
  const file = join(dir, `tour-${name.replace(/\W/g, "")}${dark ? "-dark" : ""}.html`);
  writeFileSync(file, pageHtml);
  const page = await browser.open(pathToFileURL(file).href);
  await page.waitFor(`document.querySelector(".xt-top .xt-title")?.textContent === "Tour"`, { what: "the Tour to open", timeout: 10000 });
  if (dark) {
    await page.click({ selector: ".xt-menubar-item", text: "View" });
    await page.click({ selector: ".xt-menu-item", text: "Dark Appearance" });
  }
  await page.click({ selector: ".xt-top [data-link]", text: name });
  return page;
}

async function photograph(page, name) {
  if (!process.env.XT_SHOT) return;
  await new Promise((r) => setTimeout(r, 800));
  const { data } = await page.send("Page.captureScreenshot", { format: "png" });
  writeFileSync(`${process.env.XT_SHOT}-${name}.png`, Buffer.from(data, "base64"));
}

test("the Tour's Fonts card is drawn in the font the Tour carries", { skip }, async () => {
  // FNT-10: Chrome reads the font tools/tour-font.mjs makes.
  const page = await tourCard("Fonts");
  await page.waitFor(`[...document.fonts].some((f) => f.status === "loaded") && /Tour Pixels/.test(getComputedStyle(document.querySelector('[data-name="Sample"]')).fontFamily)`, { what: "the font" });
  await photograph(page, "fonts");
});

test("the Tour's Data grids card: a line chosen is told, and 5,000 rows are shown", { skip }, async () => {
  // DGR-3, DGR-7: selectionChanged goes on to the card.
  for (const dark of [false, true]) {
    const page = await tourCard("Data grids", { dark });
    const row = `[...document.querySelectorAll('[data-name="Form"] [data-name="Name"]')].find((e) => e.offsetParent && (e.value ?? e.textContent) === "Cherry")`;
    await page.waitFor(`!!${row}`, { what: "the form's rows" });
    await new Promise((r) => setTimeout(r, 800)); // the card's push effect ends
    const [x, y] = await page.eval(`(({ x, y, width, height }) => [x + width / 2, y + height / 2])(${row}.getBoundingClientRect())`);
    for (const type of ["mousePressed", "mouseReleased"]) await page.send("Input.dispatchMouseEvent", { type, x, y, button: "left", clickCount: 1 });
    const told = `(document.querySelector('[data-name="Told"]').value ?? document.querySelector('[data-name="Told"]').textContent)`;
    await page.waitFor(`${told} === "Line 2: Cherry, 3.00"`, { what: "the line chosen" });
    // BKD-11: text like a number, as it was written.
    assert.equal(await page.eval(`document.querySelector('[data-name="Table"] [data-name="dgList"] [data-name="Price"]').value`), "0.40");
    await photograph(page, dark ? "grids-dark" : "grids");
    await page.click('[data-name="5,000 rows"]');
    await page.waitFor(`/^5,000 records/.test(${told})`, { what: "the 5,000 records" });
  }
});

test("the Tour shows styled text as the array it is", { skip }, async () => {
  // STY-5, TRV-1: the Array button opens the styledText in an arrayEditor.
  const file = join(dir, "tour-runs.html");
  writeFileSync(file, pageHtml);
  const page = await browser.open(pathToFileURL(file).href);
  await page.waitFor(`document.querySelector(".xt-top .xt-title")?.textContent === "Tour"`, { what: "the Tour to open", timeout: 10000 });
  await page.click({ selector: ".xt-top [data-link]", text: "Styled text" });
  await page.waitFor(`document.querySelector('.xt-top [data-name="Array"]')`, { what: "the Styled text card" });
  // Let the push effect finish, so the click lands on the new card.
  await new Promise((r) => setTimeout(r, 800));
  await page.click('.xt-top [data-name="Array"]');
  const tree = `document.querySelector('.xt-top [data-name="Runs"]')`;
  await page.waitFor(`/runs[^]*text\\s*quick/.test(${tree}?.textContent ?? "")`, { what: "the runs" });
  if (process.env.XT_SHOT) {
    const { data } = await page.send("Page.captureScreenshot", { format: "png" });
    writeFileSync(`${process.env.XT_SHOT}-runs.png`, Buffer.from(data, "base64"));
  }
  // Another button's text takes its place.
  await page.click('.xt-top [data-name="HTML"]');
  await page.waitFor(`!${tree}?.offsetWidth`, { what: "the array to go" });
});

test("the page opens the Tour, whose buttons work there and in a standalone", { skip }, async () => {
  // The Tour is a stack file with its handlers in its own scripts, so it
  // works the same in the page and as a standalone built from it.
  const file = join(dir, "tour-page.html");
  writeFileSync(file, pageHtml);
  const page = await browser.open(pathToFileURL(file).href);
  await page.waitFor(`document.querySelector(".xt-top .xt-title")?.textContent === "Tour"`, {
    what: "the Tour to open",
    timeout: 10000,
  });
  // The page's menus are along the screen's top (MNU-16), and the Tools menu opens the
  // Tools palette.
  await page.waitFor(`[...document.querySelectorAll("#menubar .xt-menubar-item")].map((b) => b.textContent).join() === "File,Edit,View,Tools,Windows,Help"`, {
    what: "the page's menus",
  });
  await page.click({ selector: "#menubar .xt-menubar-item", text: "Tools" });
  await page.click({ selector: ".xt-menu-item", text: "Tools Palette" });
  await page.waitFor(`[...document.querySelectorAll(".xt-title")].some((t) => t.textContent === "Tools")`, { what: "the Tools palette" });
  // Closed again, so the Tour is the front window for what follows.
  await page.click('[aria-label="Close Tools"]');
  await page.waitFor(`document.querySelector(".xt-top .xt-title")?.textContent === "Tour"`, { what: "the Tour in front" });
  // WIN-35, MNU-23: the Windows menu gets mouseDown and opens with the
  // windows open then.
  await page.click({ selector: "#menubar .xt-menubar-item", text: "Windows" });
  await page.waitFor(`[...document.querySelectorAll(".xt-menu-item")].some((i) => i.textContent.includes("Tour"))`, {
    what: "the Tour in the Windows menu",
  });
  await page.key("Escape");
  await page.waitFor(`!document.querySelector(".xt-menu-item")`, { what: "the menu to close" });
  const clickLabel = (target, label) =>
    target.eval(`(() => { const b = [...document.querySelectorAll(".xt-top button")].find((b) => b.textContent.trim() === ${JSON.stringify(label)}); b.dataset.t = "1"; })()`)
      .then(() => target.click(`[data-t="1"]`))
      .then(() => target.eval(`document.querySelector('[data-t="1"]')?.removeAttribute("data-t")`));
  const counterShows = (target, n) =>
    target.waitFor(`[...document.querySelectorAll(".xt-top textarea")].some((f) => f.value === ${JSON.stringify(n)})`, {
      what: `a counter showing ${n}`,
    });
  await page.click(`.xt-top [data-link="Parts"]`);
  await page.waitFor(`[...document.querySelectorAll(".xt-top textarea")].some((f) => f.value.startsWith("These counters"))`, {
    what: "the Parts card",
  });
  // Let the push effect finish, so the click lands on the new card.
  const settle = () => new Promise((r) => setTimeout(r, 800));
  await settle();
  await clickLabel(page, "+");
  await counterShows(page, "1");
  assert.equal(
    await page.eval(`[...document.querySelectorAll("#stacks .name")].some((n) => n.textContent === "tour.xtstack.html (built in)")`),
    true,
  );
  // File > Download as Standalone (STA-2, STA-10) offers the Tour as a web app:
  // the download is caught here, and its file read back.
  await page.eval(`(() => {
    window.offered = [];
    HTMLAnchorElement.prototype.click = function () { if (this.download) offered.push([this.download, this.href]); };
  })()`);
  await page.click({ selector: "#menubar .xt-menubar-item", text: "File" });
  await page.click({ selector: ".xt-menu-item", text: "Download as Standalone" });
  await page.waitFor(`window.offered.length === 1`, { what: "the standalone offered" });
  assert.equal(await page.eval(`window.offered[0][0]`), "tour.html");
  const html = await page.eval(`fetch(window.offered[0][1]).then((r) => r.text())`);
  const appFile = join(dir, "Tour.html");
  writeFileSync(appFile, html);
  const app = await browser.open(pathToFileURL(appFile).href);
  await app.waitFor(`document.title === "Tour"`, { what: "the standalone to open", timeout: 10000 });
  await app.click(`.xt-top [data-link="Parts"]`);
  await settle();
  await clickLabel(app, "+");
  await clickLabel(app, "+");
  await counterShows(app, "2");
});

test("leaving a card with a browser part by a visual effect makes no second browser", { skip }, async () => {
  // The effect's copy of the old card holds the part's placeholder too,
  // without a reference: "The request has no ref" came from it.
  const page = await pageWith(`
create browser "B"
set the rect of browser "B" to "20,60,220,160"
set the htmlText of browser "B" to "<p>hi</p>"
create button "Go"
set the rect of button "Go" to "20,20,140,48"
set the script of button "Go" to "on mouseUp; go card 2 with visual effect push left slowly; end mouseUp"
create card "Two"
go card 1
`);
  await page.waitFor(`document.querySelectorAll("iframe.xt-browser-frame").length === 1`, { what: "the browser part" });
  await page.eval(`(() => {
    window.framesAdded = 0;
    new MutationObserver((list) => {
      for (const m of list) for (const n of m.addedNodes) if (n.matches?.("iframe.xt-browser-frame")) window.framesAdded++;
    }).observe(document.body, { childList: true, subtree: true });
  })()`);
  await page.click(".xt-button");
  await new Promise((r) => setTimeout(r, 1800));
  assert.equal(await page.eval("window.framesAdded"), 0);
  assert.equal(await page.eval(`document.querySelectorAll("iframe.xt-browser-frame").length`), 0);
  assert.equal((await messages(page)).some((m) => m.includes("has no")), false);
  assert.equal((await consoleLines(page)).some((m) => m.includes("has no")), false);
});

test("a shift-click and a click in a field's text reach the script", { skip }, async () => {
  // KEY-4: the shiftKey during a click. EVT-5: the clickLine of a locked
  // field, where the caret landed.
  const page = await pageWith(`
create button "Mods"
set the rect of button "Mods" to "20,120,140,148"
set the script of button "Mods" to "on mouseUp; put the shiftKey && the optionKey; end mouseUp"
create field "List"
set the rect of field "List" to "20,20,220,100"
put "alpha beta" & return & "gamma" into field "List"
set the lockText of field "List" to true
set the script of field "List" to "on mouseUp; put the clickLine && the clickText; end mouseUp"
`);
  const { x, y } = await page.center(".xt-button");
  await page.send("Input.dispatchMouseEvent", { type: "mouseMoved", x, y, modifiers: 8 });
  await page.mouse("mousePressed", x, y, { modifiers: 8 });
  await page.mouse("mouseReleased", x, y, { modifiers: 8 });
  await waitForMessage(page, "down up");
  // The first word of the field's first line.
  const box = await page.eval(`(() => { const r = document.querySelector(".xt-field").getBoundingClientRect(); return { x: r.left + 12, y: r.top + 10 }; })()`);
  await page.send("Input.dispatchMouseEvent", { type: "mouseMoved", x: box.x, y: box.y });
  await page.mouse("mousePressed", box.x, box.y);
  await page.mouse("mouseReleased", box.x, box.y);
  await waitForMessage(page, "line 1 of field 1 alpha");
});

test("a script that waits shows its card change and effect at once, unless the screen is locked", { skip }, async () => {
  const page = await pageWith(`
create card "Two"
create button "Locked"
set the rect of button "Locked" to "20,60,140,88"
set the script of button "Locked" to "on mouseUp; lock screen; go card 1; put locked; wait 2 seconds; put unlocked; end mouseUp"
go card 1
create button "Go"
set the rect of button "Go" to "20,20,140,48"
set the script of button "Go" to "on mouseUp; go card 2 with visual effect dissolve; put went; wait 2 seconds; put done; end mouseUp"
`);
  const current = `document.querySelector(".xt-top .xt-card")?.dataset.ref`;
  const first = await page.eval(current);
  await page.click({ selector: ".xt-button", text: "Go" });
  await waitForMessage(page, "went");
  await page.waitFor(`${current} !== ${JSON.stringify(first)} && document.getAnimations().length > 0`, {
    what: "the new card and its dissolve while the script still waits",
    timeout: 1500,
  });
  assert.equal((await messages(page)).includes("done"), false, "the handler is still waiting");
  await waitForMessage(page, "done", 4000);
  // Back to card 1 with the screen locked: the old card stays shown
  // through the wait, and the change appears when the handler ends.
  const second = await page.eval(current);
  await page.click({ selector: ".xt-button", text: "Locked" });
  await waitForMessage(page, "locked");
  await new Promise((r) => setTimeout(r, 500));
  assert.equal(await page.eval(current), second, "a locked screen doesn't change during the wait");
  await waitForMessage(page, "unlocked", 4000);
  await page.waitFor(`${current} === ${JSON.stringify(first)}`, { what: "card 1 once the handler ends" });
});

// In the page: a line in `window.__played` for each sound Web Audio starts
// (SND-12), with whether it was stopped and how much of it was played.
const WATCH_SOUNDS = `(() => {
  window.__played = [];
  const { start, stop } = AudioBufferSourceNode.prototype;
  AudioBufferSourceNode.prototype.start = function () { const at = this.context.currentTime; this.line = { paused: false, at, heard: 0, frames: this.buffer.length }; window.__played.push(this.line); return start.call(this); };
  AudioBufferSourceNode.prototype.stop = function () { this.line.paused = true; this.line.heard = this.context.currentTime - this.line.at; return stop.call(this); };
  return 1;
})()`;

test("sounds played one after another are each heard, sent as statements too (SND-12, HND-32)", { skip }, async () => {
  // As the maintainer's Piano Widget demo plays its notes: every 160 ms,
  // each stopping the one before, then by `send "get note(...)" ... in`.
  // An <audio> element took so long to start that most weren't heard.
  const page = await pageWith(`
function le pN, pCount
  local t
  repeat pCount times
    put numToByte(pN mod 256) after t
    put pN div 256 into pN
  end repeat
  return t
end le
put numToByte(0) into tQuiet
repeat until length(tQuiet) >= 88200
  put tQuiet & tQuiet into tQuiet
end repeat
put "RIFF" & le(36 + 88200, 4) & "WAVEfmt " & le(16, 4) & le(1, 2) & le(1, 2) & le(44100, 4) & le(88200, 4) & le(2, 2) & le(16, 2) & "data" & le(88200, 4) & byte 1 to 88200 of tQuiet into tWav
repeat for each item tNote in "C4,D4,E4,F4"
  create audioClip tNote
  set the text of audioClip tNote to tWav
end repeat
create button "Piano"
set the script of button "Piano" to "function note pName" & return & "play pName" & return & "end note"
create button "Scale"
set the rect of button "Scale" to 20,20,120,44
set the script of button "Scale" to "on mouseUp" & return & "repeat for each item tNote in " & quote & "C4,D4,E4,F4" & quote & return & "play tNote" & return & "wait 160 milliseconds" & return & "end repeat" & return & "play stop" & return & "end mouseUp"
create button "Later"
set the rect of button "Later" to 20,60,120,84
set the script of button "Later" to "on mouseUp" & return & "repeat with i = 1 to 4" & return & "send " & quote & "get note(" & quote & " & quote & item i of " & quote & "C4,D4,E4,F4" & quote & " & quote & " & quote & ")" & quote & " to button " & quote & "Piano" & quote & " in i * 160 milliseconds" & return & "end repeat" & return & "end mouseUp"
put "ready"
`);
  await waitForMessage(page, "ready");
  await page.eval(WATCH_SOUNDS);
  await page.click('[data-name="Scale"]');
  await page.waitFor(`window.__played.length === 4 && window.__played[3].paused`, { what: "the scale" });
  const heard = await page.eval(`window.__played.map((p) => p.heard)`);
  assert.ok(heard.every((s) => s > 0.08), `each note is heard: ${heard}`);
  await page.click('[data-name="Later"]');
  await page.waitFor(`window.__played.length === 8`, { what: "the notes sent later" });
  const errors = (await consoleLines(page)).filter((line) => /error|understand/i.test(line));
  assert.deepEqual(errors, []);
});

test("a played sound runs to its end, and then the sound is done", { skip }, async () => {
  // SND-2: the page plays the engine's WAV; half a second of
  // notes at 120 must keep the sound busy at least that long, so a sound
  // that failed at once can't pass.
  const page = await pageWith(`
put the milliseconds into tStart
play "flute" tempo 120 "c5q"
put the sound
wait until the sound is "done"
put (the milliseconds - tStart) >= 450
`);
  await waitForMessage(page, "true");
  assert.deepEqual(await messages(page), ["flute", "true"]);
});

test("selected objects get an outline over the card, in groups too", { skip }, async () => {
  // SEL-8.
  const page = await pageWith(`
create button "A"
set the rect of button "A" to "20,20,120,48"
create group "G"
set the rect of group "G" to "20,60,200,160"
create button "B" in group "G"
set the rect of button "B" to "30,70,130,98"
set the script of button "B" to "on mouseUp; select empty; put cleared; end mouseUp"
select button "A" and button "B"
put ready
`);
  await waitForMessage(page, "ready");
  const boxes = `JSON.stringify([...document.querySelectorAll(".xt-top .xt-selected")].map((e) =>
    [e.offsetLeft, e.offsetTop, e.offsetWidth, e.offsetHeight]))`;
  await page.waitFor(`${boxes} === "[[18,18,104,32],[28,68,104,32]]"`, { what: "two outlines" });
  // The outline takes no clicks from the button under it.
  await page.click({ selector: ".xt-button", text: "B" });
  await waitForMessage(page, "cleared");
  await page.waitFor(`${boxes} === "[]"`, { what: "no outlines" });
});

test("parts moved off the card are cut off at its edges, browser parts too", { skip }, async () => {
  const page = await pageWith(`
set the rect of this stack to "200,80,500,280"
create browser "Web"
set the rect of browser "Web" to "-100,-40,100,60"
set the htmlText of browser "Web" to "<p>page</p>"
create button "Off"
set the rect of button "Off" to "100,-20,200,20"
select browser "Web"
create button "Away"
set the rect of button "Away" to "20,120,120,150"
set the script of button "Away" to "on mouseUp; set the loc of browser 1 to 900,100; put moved; end mouseUp"
put ready
`);
  await waitForMessage(page, "ready");
  // What is at a point of the card, also outside it.
  const at = (x, y) => page.eval(`(() => {
    const c = document.querySelector(".xt-top .xt-card").getBoundingClientRect();
    return document.elementFromPoint(c.left + ${x}, c.top + ${y})?.className ?? "";
  })()`);
  await page.waitFor(`document.querySelector(".xt-browser-frame")?.style.clipPath`, { what: "the clipped browser" });
  assert.match(await at(50, 30), /xt-browser-frame/);
  assert.doesNotMatch(await at(-50, 30), /xt-browser-frame/);
  assert.doesNotMatch(await at(50, -10), /xt-browser-frame/);
  assert.match(await at(150, 10), /xt-button/);
  assert.doesNotMatch(await at(150, -10), /xt-button/);
  // A selected one stays visible: its outline's animation never ends.
  assert.equal(await page.eval(`document.querySelector(".xt-browser-frame").style.visibility`), "");
  await page.click({ selector: ".xt-button", text: "Away" });
  await waitForMessage(page, "moved");
  assert.doesNotMatch(await at(900, 100), /xt-browser-frame/);
  assert.doesNotMatch(await at(350, 100), /xt-browser-frame/);
});

test("an image draws the SVG a script gives it", { skip }, async () => {
  // DRW-1: with no namespace of its own, which a browser wouldn't draw.
  const page = await pageWith(`
create image "Dot"
set the rect of image "Dot" to "20,20,60,60"
set the text of image "Dot" to drawingSvgCompile("<svg width='12' height='8'><circle cx='6' cy='4' r='3'/></svg>")
put ready
`);
  await waitForMessage(page, "ready");
  // A picture the browser can't draw has no width of its own.
  await page.waitFor(`document.querySelector(".xt-card img")?.naturalWidth === 12`, { what: "the drawn SVG" });
});

test("an image's svgXML becomes pixels of its size", { skip }, async () => {
  // DRW-4: again after each change of size. A PNG has its width at byte 20.
  const page = await pageWith(`
create image "Dot"
set the rect of image "Dot" to "20,20,60,50"
set the svgXML of image "Dot" to "<svg viewBox='0 0 10 10'><circle cx='5' cy='5' r='4'/></svg>"
create button "Size"
set the rect of button "Size" to "100,20,200,50"
set the script of button "Size" to "on mouseUp; put pixels && byteToNum(byte 20 of the text of image 1); set the width of image 1 to 90; end mouseUp"
put ready
`);
  await waitForMessage(page, "ready");
  const settle = () => new Promise((done) => setTimeout(done, 500));
  await settle();
  await page.click({ selector: ".xt-button", text: "Size" });
  await waitForMessage(page, "pixels 40");
  await settle();
  await page.click({ selector: ".xt-button", text: "Size" });
  await waitForMessage(page, "pixels 90");
});

test("with the pointer tool, clicks and drags select instead of using", { skip }, async () => {
  // EDM-3, EDM-4
  const page = await pageWith(`
create button "A"
set the rect of button "A" to "20,20,120,50"
set the script of button "A" to "on mouseUp; put clicked; end mouseUp"
create button "B"
set the rect of button "B" to "140,20,240,50"
set the script of this card to "on selectedObjectChanged; put the number of lines in the selectedObjects; end selectedObjectChanged"
choose pointer tool
put ready
`);
  await waitForMessage(page, "ready");
  await page.click({ selector: ".xt-button", text: "A" });
  await waitForMessage(page, "1");
  await page.waitFor(`document.querySelectorAll(".xt-selected").length === 1`, { what: "the outline" });
  // From an empty place, around both. The moves are real pointer events.
  await page.eval(`(() => {
    const card = document.querySelector(".xt-card");
    const c = card.getBoundingClientRect();
    const at = (type, x, y) => new PointerEvent(type, { bubbles: true, button: 0, buttons: 1, clientX: c.left + x, clientY: c.top + y });
    card.dispatchEvent(at("pointerdown", 5, 5));
    window.dispatchEvent(at("pointermove", 200, 60));
    window.dispatchEvent(at("pointerup", 200, 60));
  })()`);
  await waitForMessage(page, "2");
  assert.equal((await messages(page)).includes("clicked"), false);
});

test("Option-click selects a control that can't be selected, and doesn't use it", { skip }, async () => {
  // EDM-13, and EDM-3: a plain click still uses it.
  const page = await pageWith(`
create button "A"
set the rect of button "A" to "10,10,90,40"
set the cantSelect of button "A" to true
set the script of button "A" to "on mouseUp; put clicked; end mouseUp"
set the script of this card to "on selectedObjectChanged; put the number of lines in the selectedObjects; end selectedObjectChanged"
choose pointer tool
put ready
`);
  await waitForMessage(page, "ready");
  await page.click(".xt-button", { modifiers: 1 });
  await page.waitFor(`document.querySelectorAll(".xt-selected").length === 1`, { what: "the outline" });
  await waitForMessage(page, "1");
  assert.equal((await messages(page)).includes("clicked"), false);
  await page.click(".xt-button");
  await waitForMessage(page, "clicked");
});

test("controls are moved and resized with the mouse", { skip }, async () => {
  // EDM-5, EDM-6
  const page = await pageWith(`
create button "A"
set the rect of button "A" to "20,20,120,50"
set the script of this card to "on moveControl; put the rect of the target; end moveControl" & return & "on resizeControl; put the rect of the target; end resizeControl"
choose pointer tool
put ready
`);
  await waitForMessage(page, "ready");
  await page.drag(".xt-button", 40, 30);
  await waitForMessage(page, "60,50,160,80");
  await page.waitFor(`document.querySelectorAll(".xt-handle").length === 8`, { what: "the handles" });
  await page.drag(".xt-handle-se", 20, 10);
  await waitForMessage(page, "60,50,180,90");
  // While it is dragged it follows, and a drag back to the start leaves it.
  const left = () => page.eval(`Math.round(document.querySelector(".xt-button").getBoundingClientRect().left)`);
  const start = await left();
  const { x, y } = await page.center(".xt-button");
  await page.mouse("mousePressed", x, y);
  await page.mouse("mouseMoved", x + 50, y);
  await page.waitFor(`Math.round(document.querySelector(".xt-button").getBoundingClientRect().left) === ${start + 50}`, { what: "the button to follow" });
  await page.mouse("mouseMoved", x, y);
  await page.mouse("mouseReleased", x, y);
  await page.waitFor(`Math.round(document.querySelector(".xt-button").getBoundingClientRect().left) === ${start}`, { what: "the button back" });
});

test("a control is drawn at its new size while it is resized", { skip }, async () => {
  // EDM-6: the shape is drawn again as the handle moves, not only on
  // release; a drag back to where it started leaves it as it was.
  const page = await pageWith(`
create graphic "P"
set the style of graphic "P" to "polygon"
set the points of graphic "P" to "20,20" & return & "100,20" & return & "60,80"
choose pointer tool
put ready
`);
  await waitForMessage(page, "ready");
  const shape = () => page.eval(`document.querySelector(".xt-top .xt-graphic path")?.getAttribute("d") ?? ""`);
  await page.click(".xt-top .xt-graphic");
  await page.waitFor(`document.querySelectorAll(".xt-handle").length === 8`, { what: "the handles" });
  const start = await shape();
  const { x, y } = await page.center(".xt-handle-se");
  await page.mouse("mousePressed", x, y);
  await page.mouse("mouseMoved", x + 40, y + 40);
  await page.waitFor(
    `(document.querySelector(".xt-top .xt-graphic path")?.getAttribute("d") ?? "") !== ${JSON.stringify(start)}`,
    { what: "the shape drawn at the new size" },
  );
  await page.mouse("mouseMoved", x, y);
  await page.mouse("mouseReleased", x, y);
  await page.waitFor(
    `(document.querySelector(".xt-top .xt-graphic path")?.getAttribute("d") ?? "") === ${JSON.stringify(start)}`,
    { what: "the shape as it was" },
  );
});

test("the Delete key deletes what is selected, and Command-Z brings it back", { skip }, async () => {
  // EDM-10
  const page = await pageWith(`
create button "A"
set the rect of button "A" to "20,20,120,50"
choose pointer tool
put ready
`);
  await waitForMessage(page, "ready");
  // The stack's own window: the Message Box palette has buttons too (MSG-4).
  await page.click(".xt-top .xt-button");
  await page.waitFor(`document.querySelectorAll(".xt-handle").length === 8`, { what: "the handles" });
  await page.send("Input.dispatchKeyEvent", { type: "keyDown", key: "Backspace", code: "Backspace", windowsVirtualKeyCode: 8 });
  await page.send("Input.dispatchKeyEvent", { type: "keyUp", key: "Backspace", code: "Backspace", windowsVirtualKeyCode: 8 });
  await page.waitFor(`!document.querySelector(".xt-top .xt-button")`, { what: "the button gone" });
  // Command on macOS, Control elsewhere; the page takes either.
  for (const modifiers of [4, 2]) {
    await page.send("Input.dispatchKeyEvent", { type: "keyDown", key: "z", code: "KeyZ", windowsVirtualKeyCode: 90, modifiers });
    await page.send("Input.dispatchKeyEvent", { type: "keyUp", key: "z", code: "KeyZ", windowsVirtualKeyCode: 90, modifiers });
    if (await page.eval(`!!document.querySelector(".xt-top .xt-button")`)) break;
  }
  await page.waitFor(`!!document.querySelector(".xt-top .xt-button")`, { what: "the button back" });
});

test("a window resizes from its edges and corners, with resize cursors", { skip }, async () => {
  // WIN-17: the left edge moves the window as well.
  const page = await pageWith(`
set the resizable of this stack to true
set the script of this card to "on resizeStack; put the rect of this stack; end resizeStack"
put the rect of this stack
`);
  const rect = await page.waitFor(
    `(window.xtUi?.puts ?? []).find((t) => t.split(",").length === 4) ?? null`,
    { what: "the stack's rect" },
  );
  const [left, top, right, bottom] = rect.split(",").map(Number);
  assert.equal(await page.eval(`getComputedStyle(document.querySelector(".xt-top > .xt-edge-w")).cursor`), "ew-resize");
  assert.equal(await page.eval(`getComputedStyle(document.querySelector(".xt-top > .xt-edge-ne")).cursor`), "nesw-resize");
  await page.drag(".xt-top > .xt-edge-w", -30, 0);
  await waitForMessage(page, `${left - 30},${top},${right},${bottom}`);
  await page.drag(".xt-top > .xt-grip", 20, 10);
  await waitForMessage(page, `${left - 30},${top},${right + 20},${bottom + 10}`);
  // WIN-21: resizeStack comes while the grip is still held.
  const { x, y } = await page.center(".xt-top > .xt-grip");
  await page.mouse("mousePressed", x, y);
  await page.mouse("mouseMoved", x + 15, y + 5);
  await waitForMessage(page, `${left - 30},${top},${right + 35},${bottom + 15}`);
  await page.mouse("mouseReleased", x + 15, y + 5);
});

test("a window with no decorations shows no title", { skip }, async () => {
  // A native app's own stack is drawn this way (STA-4).
  const page = await pageWith(`
set the decorations of this stack to empty
put ready
`);
  await waitForMessage(page, "ready");
  assert.equal(await page.eval(`getComputedStyle(document.querySelector(".xt-top > .xt-titlebar")).display`), "none");
});

test("a scaled window is drawn larger, and clicks and resizing keep the stack's units", { skip }, async () => {
  // WIN-32: at scaleFactor 2 a button 100 wide is drawn 200 wide; a click
  // on it gives the clickLoc in the stack's units; dragging the grip 20
  // page pixels makes the card 10 wider.
  // Small, so the window drawn at 2 fits the test's screen, grip and all.
  const page = await pageWith(`
set the resizable of this stack to true
set the rect of this stack to "40,60,240,180"
create button "B"
set the rect of button "B" to "10,10,110,40"
set the script of button "B" to "on mouseUp; put the clickLoc; end mouseUp"
set the script of this card to "on resizeStack; put the rect of this stack; end resizeStack"
set the scaleFactor of this stack to 2
put the rect of this stack
`);
  const rect = await page.waitFor(
    `(window.xtUi?.puts ?? []).find((t) => t.split(",").length === 4) ?? null`,
    { what: "the stack's rect" },
  );
  const [left, top, right, bottom] = rect.split(",").map(Number);
  assert.equal(await page.eval(`Math.round(document.querySelector(".xt-top .xt-button").getBoundingClientRect().width)`), 200);
  const card = await page.eval(`(() => { const r = document.querySelector(".xt-top .xt-card").getBoundingClientRect(); return { x: r.left, y: r.top, w: r.width }; })()`);
  assert.equal(Math.round(card.w), (right - left) * 2);
  await page.mouse("mousePressed", card.x + 120, card.y + 50);
  await page.mouse("mouseReleased", card.x + 120, card.y + 50);
  await waitForMessage(page, "60,25");
  await page.drag(".xt-top > .xt-grip", 20, 10);
  await waitForMessage(page, `${left},${top},${right + 10},${bottom + 5}`);
});

test("a card with its own scale is zoomed inside its window, which scrolls", { skip }, async () => {
  // WIN-33: the window keeps its size; a button 100 wide is drawn 200
  // wide; a click gives the clickLoc in the card's units.
  const page = await pageWith(`
create button "B"
set the rect of button "B" to "10,10,110,40"
set the script of button "B" to "on mouseUp; put the clickLoc; end mouseUp"
set the scaleFactor of this card to 2
put the rect of this stack
`);
  const rect = await page.waitFor(
    `(window.xtUi?.puts ?? []).find((t) => t.split(",").length === 4) ?? null`,
    { what: "the stack's rect" },
  );
  const [left, , right] = rect.split(",").map(Number);
  const surface = await page.eval(`(() => { const s = document.querySelector(".xt-top .xt-surface"); return s ? { w: Math.round(s.getBoundingClientRect().width), scrolls: s.scrollWidth > s.clientWidth } : null; })()`);
  assert.equal(surface.w, right - left);
  assert.equal(surface.scrolls, true);
  assert.equal(await page.eval(`Math.round(document.querySelector(".xt-top .xt-button").getBoundingClientRect().width)`), 200);
  const card = await page.eval(`(() => { const r = document.querySelector(".xt-top .xt-card").getBoundingClientRect(); return { x: r.left, y: r.top }; })()`);
  await page.mouse("mousePressed", card.x + 120, card.y + 50);
  await page.mouse("mouseReleased", card.x + 120, card.y + 50);
  await waitForMessage(page, "60,25");
});

test("pick shows a list; three buttons stack, the default on top, and it chooses lines (PCK-1, PCK-4)", { skip }, async () => {
  const page = await browser.open(
    autorunPage(`pick multiple "Which?" from "Ace" & return & "King" & return & "Queen" with "Quit" or "Skip" or "Go"
put it`),
  );
  await page.waitFor(`!!document.querySelector("dialog[open] .pick-list")`, { what: "the pick dialog" });
  const shown = await page.eval(`(() => {
    const d = document.querySelector("dialog[open]");
    const tops = [...d.querySelectorAll(".actions button")]
      .map((b) => [b.textContent, b.getBoundingClientRect().top])
      .sort((a, b) => a[1] - b[1]);
    return {
      items: [...d.querySelectorAll(".pick-list option")].map((o) => o.textContent),
      multiple: d.querySelector(".pick-list").multiple,
      order: tops.map((t) => t[0]),
    };
  })()`);
  assert.deepEqual(shown, { items: ["Ace", "King", "Queen"], multiple: true, order: ["Go", "Skip", "Quit"] });
  await page.eval(`(() => {
    const options = document.querySelectorAll("dialog[open] .pick-list option");
    options.forEach((o, i) => (o.selected = i !== 1));
  })()`);
  await page.click("dialog[open] .actions .default");
  await waitForMessage(page, "1,3");
});

test("a table's cells are edited in place: openCell, closeCell, Tab, Return, and soft returns (TBL-9 to TBL-11)", { skip }, async () => {
  const page = await pageWith(`
create field "T"
set the rect of field "T" to "20,20,320,120"
set the style of field "T" to "table"
set the tabStops of field "T" to 100
put "a" & tab & "b" & return & "c" & tab & "d" into field "T"
put "on openCell c, r" & return & "put " & quote & "open " & quote & " & c & comma & r" & return & "end openCell" & return into s
put "on closeCell c, r" & return & "put cell c, r of me into x" & return after s
put "replace softReturn with " & quote & "/" & quote & " in x" & return after s
put "put " & quote & "close " & quote & " & c & comma & r && x" & return & "end closeCell" after s
set the script of field "T" to s
`);
  await page.click('.xt-list-row[data-line="1"] .xt-cell[data-column="2"]');
  await waitForMessage(page, "open 2,1");
  await page.waitFor(`document.activeElement?.classList.contains("xt-cell-editor")`, { what: "the cell editor" });
  await page.type("B1");
  await page.key("Tab");
  await waitForMessage(page, "close 2,1 B1");
  // Tab went on to the next column of the same row.
  await waitForMessage(page, "open 3,1");
  await page.key("Escape");
  // A soft return with Shift-Return; Return then moves down a row.
  await page.click('.xt-list-row[data-line="2"] .xt-cell[data-column="1"]');
  await waitForMessage(page, "open 1,2");
  await page.waitFor(`document.activeElement?.classList.contains("xt-cell-editor")`, { what: "the cell editor" });
  await page.type("x");
  await page.key("Enter", { shift: true });
  await page.type("y");
  await page.key("Enter");
  await waitForMessage(page, "close 1,2 x/y");
  await waitForMessage(page, "open 1,3");
  await page.key("Escape");
  // The row with the soft return is drawn taller.
  await page.waitFor(`(() => {
    const rows = document.querySelectorAll(".xt-list-row");
    return rows.length >= 2 && rows[1].getBoundingClientRect().height > rows[0].getBoundingClientRect().height * 1.5;
  })()`, { what: "the second row to be two lines tall" });
});

test("a click is handled during wait with messages", { skip }, async () => {
  // CTL-14: the click's handler runs while the script waits, and the wait
  // still ends after its time.
  const page = await pageWith(`
create button "Go"
set the rect of button "Go" to "20,20,140,48"
set the script of button "Go" to "on mouseUp; put clicked; end mouseUp"
set the script of this card to "on waiter" & return & "put start" & return & "wait 2 seconds with messages" & return & "put done" & return & "end waiter"
send "waiter" to this card in 10 milliseconds
`);
  await waitForMessage(page, "start");
  const r = JSON.parse(await page.eval(`JSON.stringify(document.querySelector('.xt-top [data-name="Go"]').getBoundingClientRect())`));
  const [x, y] = [r.x + r.width / 2, r.y + r.height / 2];
  const click = async () => {
    await page.send("Input.dispatchMouseEvent", { type: "mousePressed", x, y, button: "left", clickCount: 1 });
    await page.send("Input.dispatchMouseEvent", { type: "mouseReleased", x, y, button: "left", clickCount: 1 });
  };
  await click();
  await waitForMessage(page, "clicked");
  assert.deepEqual(await messages(page), ["start", "clicked"], "while still waiting");
  await waitForMessage(page, "done");
  assert.deepEqual(await messages(page), ["start", "clicked", "done"]);
});

test("the system's clipboard is read and written, by the browser's own (CPY-5, CPY-7)", { skip }, async () => {
  // A stand-in clipboard, so the test leaves the computer's alone.
  const page = await pageWith(`
create field "F"
set the rect of field "F" to "20,20,200,60"
put "one two" into field "F"
create button "Go"
set the rect of button "Go" to "20,80,140,108"
set the script of button "Go" to "on mouseUp; select word 1 of field 1; copy; put the clipboardData[" & quote & "text" & quote & "]; end mouseUp"
create button "Paste"
set the rect of button "Paste" to "20,120,140,148"
set the script of button "Paste" to "on mouseUp; select after field 1; paste; put field 1; end mouseUp"
`);
  await page.eval(`(() => {
    const own = { items: [], refuse: false };
    window.ownClipboard = own;
    Object.defineProperty(navigator, "clipboard", { value: {
      read: async () => own.items,
      write: async (items) => { if (own.refuse) throw new Error("no"); own.items = items; },
      writeText: async (text) => { own.items = [new ClipboardItem({ "text/plain": new Blob([text], { type: "text/plain" }) })]; },
    } });
  })()`);
  await page.click('.xt-top [data-name="Go"]');
  await waitForMessage(page, "one");
  assert.equal(await page.eval(`window.ownClipboard.items[0].getType("text/plain").then((b) => b.text())`), "one");
  // Another program copies something.
  await page.eval(`window.ownClipboard.items = [new ClipboardItem({ "text/plain": new Blob(["theirs"], { type: "text/plain" }) })]; 0`);
  await page.click('.xt-top [data-name="Paste"]');
  await waitForMessage(page, "one twotheirs");
  // Refused by the browser: the engine's own copy stands.
  await page.eval(`window.ownClipboard.refuse = true; window.xtUi.puts.length = 0; 0`);
  await page.click('.xt-top [data-name="Go"]');
  await waitForMessage(page, "one");
});

test("in the Mac app, the Edit menu is for objects while they are edited, and the system's while typing (MNU-34)", { skip }, async () => {
  const url = autorunPage(`
create stack "S"
go stack "S"
create button "B"
create menu "Edit"
put "Copy/C" into menu "Edit"
set the script of this card to "on edit; choose pointer tool; end edit"
send "edit" to this card in 700 milliseconds`);
  const file = fileURLToPath(url.replace(/#.*/, ""));
  writeFileSync(
    file,
    readFileSync(file, "utf8").replace(
      "<head>",
      `<head><script>
    window.xtNativeApp = { key: "k", menus: "screen" };
    window.edits = [];
    window.ipc = { postMessage(text) {
      let req;
      try { req = JSON.parse(text); } catch { return; }
      if (req.op === "menubar") window.edits.push(req.menus.find((m) => m.title === "Edit")?.objects === true);
      if (req.id) queueMicrotask(() => xtNative.reply(req.id, { ok: false, error: "no" }));
    } };
  </script>`,
    ),
  );
  const page = await browser.open(url);
  await page.waitFor(`window.edits.length > 0`, { what: "the menus" });
  assert.equal(await page.eval(`window.edits[0]`), false, "with the Browse tool");
  await page.waitFor(`window.edits.at(-1) === true`, { what: "the Edit menu for objects" });
  // Typing in the page's own box.
  await page.eval(`(() => { const i = document.body.appendChild(document.createElement("input")); i.id = "typing"; i.focus(); return 0; })()`);
  await page.waitFor(`window.edits.at(-1) === false`, { what: "the system's Edit menu" });
  await page.eval(`document.getElementById("typing").blur()`);
  await page.waitFor(`window.edits.at(-1) === true`, { what: "the Edit menu for objects again" });
});

test("in a native app, the Windows menu lists the windows, and the View menu checks the look chosen (MNU-52)", { skip }, async () => {
  // The system's menu bar sends no mouseDown, which fills them in the page.
  const file = join(dir, "windows-menu.html");
  writeFileSync(
    file,
    pageHtml.replace(
      "<head>",
      `<head><script>
    window.xtNativeApp = { key: "k", menus: "screen" };
    window.menus = [];
    window.sent = 0;
    window.ipc = { postMessage(text) {
      let req;
      try { req = JSON.parse(text); } catch { return; }
      if (req.op === "menubar") { window.menus = req.menus; window.sent++; }
      if (req.id) queueMicrotask(() => xtNative.reply(req.id, { ok: false, error: "no" }));
    } };
    window.listed = (title) => (window.menus.find((m) => m.title === title)?.items ?? []).map((i) => (i.separator ? "-" : (i.checked === true || i.checked === "true" ? "*" : "") + i.label));
  </script>`,
    ),
  );
  const page = await browser.open(pathToFileURL(file).href);
  const pick = (title, label) =>
    page.eval(`(() => { const m = menus.find((m) => m.title === ${JSON.stringify(title)}); const i = m.items.find((i) => i.label === ${JSON.stringify(label)}); xtNative.menu(m.ref, String(i.line)); return 0; })()`);
  await page.waitFor(`listed("Windows").includes("*Tour")`, { what: "the Tour in the Windows menu", timeout: 10000 });
  await pick("File", "New Stack");
  await page.waitFor(`listed("Windows").includes("*Untitled 1") && listed("Windows").includes("Tour")`, { what: "the new stack in front, and the Tour" });
  assert.equal(await page.eval(`listed("Windows")[0]`), "Gather All Windows");
  // Nothing goes on sending them.
  const sent = await page.eval("sent");
  await new Promise((r) => setTimeout(r, 400));
  assert.equal(await page.eval("sent"), sent);
  await pick("View", "Dark Appearance");
  await page.waitFor(`listed("View").includes("*Dark Appearance")`, { what: "the look checked" });
  await pick("Windows", "Tour");
  await page.waitFor(`listed("Windows").includes("*Tour")`, { what: "the Tour in front again" });
});

test("graphic effects draw around and over a part's own pixels", { skip }, async () => {
  // FX-4: a drop shadow at angle 0 lies to the right (OXT-Beyond,
  // 2026-12-17); a color overlay covers the part; a glow follows an oval's
  // outline, so the box's corner stays clear.
  const page = await pageWith(`create graphic "Shadowed"
set the rect of it to 40,40,80,80
set the backColor of it to "0,0,255"
set the dropShadow["color"] of it to "255,0,0"
set the dropShadow["size"] of it to 0
set the dropShadow["distance"] of it to 20
set the dropShadow["angle"] of it to 0
set the dropShadow["opacity"] of it to 255
create graphic "Covered"
set the rect of it to 140,40,180,80
set the backColor of it to "0,0,255"
set the colorOverlay["color"] of it to "0,255,0"
set the colorOverlay["opacity"] of it to 255
create graphic "Glowing"
set the style of it to "oval"
set the rect of it to 240,40,300,100
set the backColor of it to "0,0,255"
set the outerGlow["color"] of it to "255,0,0"
set the outerGlow["size"] of it to 4
set the outerGlow["spread"] of it to 255
set the outerGlow["opacity"] of it to 255
hide message box
put "set up"`);
  await waitForMessage(page, "set up");
  assert.match(await page.eval(`getComputedStyle(document.querySelector('[data-name="Shadowed"]')).filter`), /url\(/);
  const { data } = await page.send("Page.captureScreenshot", { format: "png" });
  if (process.env.XT_SHOT) writeFileSync(`${process.env.XT_SHOT}-effects.png`, Buffer.from(data, "base64"));
  // The page decodes its own screenshot, and reads a pixel at a point
  // relative to a part's box.
  await page.eval(`window.shot = new Promise((done) => {
    const img = new Image();
    img.onload = () => {
      const c = document.createElement("canvas");
      c.width = img.width; c.height = img.height;
      c.getContext("2d").drawImage(img, 0, 0);
      done(c.getContext("2d"));
    };
    img.src = "data:image/png;base64,${data}";
  }); true`);
  const pixel = (name, dx, dy) =>
    page.eval(`window.shot.then((g) => {
      const r = document.querySelector('[data-name="${name}"]').getBoundingClientRect();
      const scale = g.canvas.width / innerWidth;
      return [...g.getImageData(Math.round((r.left + ${dx}) * scale), Math.round((r.top + ${dy}) * scale), 1, 1).data.slice(0, 3)].join();
    })`);
  assert.equal(await pixel("Shadowed", 20, 20), "0,0,255", "the part itself");
  assert.equal(await pixel("Shadowed", 50, 20), "255,0,0", "its shadow, to the right");
  assert.notEqual(await pixel("Shadowed", 20, 50), "255,0,0", "nothing below");
  assert.equal(await pixel("Covered", 20, 20), "0,255,0", "the overlay");
  assert.equal(await pixel("Glowing", 30, -3), "255,0,0", "the glow above the oval");
  assert.notEqual(await pixel("Glowing", 1, 1), "255,0,0", "not in the box's corner");
});

test("gradients fill graphics, buttons and cards as OXT draws them", { skip }, async () => {
  // GRD-5: the snapshot sample of OXT-Beyond 2026-12-17: a red to blue
  // ramp from the middle to the right edge, via the bottom edge.
  const page = await pageWith(`set the rect of this stack to 100,100,500,300
create graphic "Linear"
set the rect of it to 20,20,120,120
set the lineSize of it to 0
set the fillGradient["ramp"] of it to "0,255,0,0" & return & "1,0,0,255"
set the fillGradient["from"] of it to "70,70"
set the fillGradient["to"] of it to "120,70"
set the fillGradient["via"] of it to "70,120"
create graphic "Conical"
set the rect of it to 140,20,240,120
set the lineSize of it to 0
set the fillGradient["type"] of it to "conical"
set the fillGradient["ramp"] of it to "0,255,0,0" & return & "1,0,0,255"
set the fillGradient["from"] of it to "190,70"
set the fillGradient["to"] of it to "240,70"
set the fillGradient["via"] of it to "190,120"
create button "Button"
set the rect of it to 260,20,360,60
set the backGradient["ramp"] of it to "0,0,255,0" & return & "1,0,255,0"
set the backGradient["type"] of this card to "radial"
hide message box
put "set up"`);
  await waitForMessage(page, "set up");
  assert.match(await page.eval(`document.querySelector(".xt-card").style.background`), /url\("data:image\/png/, "the card's gradient");
  const { data } = await page.send("Page.captureScreenshot", { format: "png" });
  if (process.env.XT_SHOT) writeFileSync(`${process.env.XT_SHOT}-gradients.png`, Buffer.from(data, "base64"));
  await page.eval(`window.shot = new Promise((done) => {
    const img = new Image();
    img.onload = () => {
      const c = document.createElement("canvas");
      c.width = img.width; c.height = img.height;
      c.getContext("2d").drawImage(img, 0, 0);
      done(c.getContext("2d"));
    };
    img.src = "data:image/png;base64,${data}";
  }); true`);
  const red = (name, dx, dy) =>
    page.eval(`window.shot.then((g) => {
      const r = document.querySelector('[data-name="${name}"]').getBoundingClientRect();
      const scale = g.canvas.width / innerWidth;
      return g.getImageData(Math.round((r.left + ${dx} + 0.5) * scale), Math.round((r.top + ${dy} + 0.5) * scale), 1, 1).data[0];
    })`);
  const near = async (name, dx, dy, want) => {
    const got = await red(name, dx, dy);
    assert.ok(Math.abs(got - want) <= 12, `${name} at ${dx},${dy}: red ${got}, OXT ${want}`);
  };
  // OXT's samples: linear 75,50 → 125; 90,60 → 48; 30,50 → 255.
  await near("Linear", 75, 50, 125);
  await near("Linear", 90, 60, 48);
  await near("Linear", 30, 50, 255);
  // conical 50,75 → 193; 30,50 → 129; 60,40 → 30.
  await near("Conical", 50, 75, 193);
  await near("Conical", 30, 50, 129);
  await near("Conical", 60, 40, 30);
  assert.equal(await page.eval(`window.shot.then((g) => {
    const r = document.querySelector('[data-name="Button"]').getBoundingClientRect();
    const scale = g.canvas.width / innerWidth;
    return [...g.getImageData(Math.round((r.left + 50) * scale), Math.round((r.top + 30) * scale), 1, 1).data.slice(0, 3)].join();
  })`), "0,255,0");
});

test("a gradient's handles drag its from, to and via points", { skip }, async () => {
  // GRD-7: shown while the graphic's editMode is fillGradient, from the
  // gradient's points; a drag moves the point, and undo takes it back.
  const page = await pageWith(`
create graphic "G"
set the rect of graphic "G" to 20,20,120,120
set the fillGradient["type"] of graphic "G" to "radial"
set the editMode of graphic "G" to "fillGradient"
create button "Show"
set the rect of button "Show" to "200,20,300,50"
set the script of button "Show" to "on mouseUp; put the fillGradient[" & quote & "to" & quote & "] of graphic 1; end mouseUp"
create button "Undo"
set the rect of button "Undo" to "200,60,300,90"
set the script of button "Undo" to "on mouseUp; undo; end mouseUp"
put ready
`);
  await waitForMessage(page, "ready");
  await page.waitFor(`document.querySelectorAll(".xt-gradient-point").length === 3`, { what: "three handles" });
  const at = (key) => page.eval(`(() => { const s = document.querySelector('.xt-gradient-${key}').style; return s.left + "," + s.top; })()`);
  assert.equal(await at("from"), "70px,70px");
  assert.equal(await at("to"), "108px,70px");
  assert.equal(await at("via"), "70px,108px");
  await page.drag(".xt-gradient-to", -20, 15);
  await page.click({ selector: ".xt-button", text: "Show" });
  await waitForMessage(page, "88,85");
  await page.waitFor(`document.querySelector('.xt-gradient-to').style.left === "88px"`, { what: "the handle where it was dropped" });
  await page.click({ selector: ".xt-button", text: "Undo" });
  await page.click({ selector: ".xt-button", text: "Show" });
  await waitForMessage(page, "108,70");
});

test("the Gradient Ramp Editor stand-in draws its stops and edits them with the mouse", { skip }, async () => {
  // GRE-4: a press on the ramp adds a stop of its color there and chooses
  // it; dragging a stop moves it; each change sends its message.
  const page = await pageWith(`
create widget "Ramp" as "com.livecode.widget.gradientrampeditor"
set the rect of widget "Ramp" to 20,20,320,140
set the gradientStops of widget "Ramp" to "0,255,0,0,255" & return & "1,0,0,255,255"
set the script of widget "Ramp" to "on gradientStopsChanged; put the gradientStops of me into t; replace return with space in t; put t; end gradientStopsChanged" & return & "on selectedStopChanged p; put " & quote & "chose " & quote & " & p; end selectedStopChanged"
put ready
`);
  await waitForMessage(page, "ready");
  await page.waitFor(`document.querySelectorAll('.xt-ramp-stop').length === 2`, { what: "two stops" });
  if (process.env.XT_SHOT) {
    const { data } = await page.send("Page.captureScreenshot", { format: "png" });
    writeFileSync(`${process.env.XT_SHOT}-ramp.png`, Buffer.from(data, "base64"));
  }
  // A press halfway along adds a purple stop there.
  const box = await page.eval(`(() => { const r = document.querySelector('[data-name="Ramp"]').getBoundingClientRect(); return [r.left, r.top, r.width, r.height]; })()`);
  const [left, top, width] = box;
  const at = (offset) => left + 9 + offset * (width - 18);
  await page.mouse("mousePressed", at(0.5), top + 60);
  await page.mouse("mouseReleased", at(0.5), top + 60);
  await waitForMessage(page, "0,255,0,0,255 1,0,0,255,255 0.5,128,0,128,255");
  await waitForMessage(page, "chose 3");
  // Dragging the first stop a quarter along. Nothing is drawn again while
  // it moves, and the release is one job for the engine, so the screen is
  // drawn again once, not once for each property and message.
  await page.eval(`(() => {
    window.redraws = 0;
    new MutationObserver((list) => {
      for (const m of list) for (const n of m.addedNodes) if (n.classList?.contains("xt-screen")) window.redraws++;
    }).observe(document.body, { childList: true, subtree: true });
  })()`);
  await page.mouse("mousePressed", at(0), top + 110);
  await page.mouse("mouseMoved", at(0.1), top + 110, { buttons: 1 });
  await page.mouse("mouseMoved", at(0.25), top + 110, { buttons: 1 });
  assert.equal(await page.eval("window.redraws"), 0);
  await page.mouse("mouseReleased", at(0.25), top + 110);
  await waitForMessage(page, "chose 1");
  await waitForMessage(page, "0.25,255,0,0,255 1,0,0,255,255 0.5,128,0,128,255");
  await new Promise((r) => setTimeout(r, 300));
  assert.equal(await page.eval("window.redraws"), 1);
});

test("a piano's keys send noteOn and noteOff, and dragging plays each key in turn", { skip }, async () => {
  // PNO-9, PNO-10: the page draws the keys and tells the engine only when
  // the key under the pointer changes; the chord and the names are the
  // engine's.
  const page = await pageWith(`
create piano "Keys"
set the rect of piano "Keys" to 20,20,300,120
set the lowOctave of piano "Keys" to 4
set the highOctave of piano "Keys" to 4
set the chordPreset of piano "Keys" to "Major Triad"
set the script of piano "Keys" to "on noteOn n, m; put " & quote & "on " & quote & " & n && m; end noteOn" & return & "on noteOff n, m; put " & quote & "off " & quote & " & n; end noteOff"
put ready
`);
  await waitForMessage(page, "ready");
  await page.waitFor(`document.querySelectorAll('.xt-piano path').length === 12`, { what: "an octave of keys" });
  if (process.env.XT_SHOT) {
    const { data } = await page.send("Page.captureScreenshot", { format: "png" });
    writeFileSync(`${process.env.XT_SHOT}-piano.png`, Buffer.from(data, "base64"));
  }
  const [left, top, width] = await page.eval(`(() => { const r = document.querySelector('[data-name="Keys"]').getBoundingClientRect(); return [r.left, r.top, r.width, r.height]; })()`);
  const white = (i) => left + ((i + 0.5) * width) / 7;
  // C4, low on the key, where no black key is: middle C and its triad.
  await page.mouse("mousePressed", white(0), top + 90);
  await waitForMessage(page, "on 60,64,67 C4,E4,G4");
  await page.waitFor(`document.querySelector('.xt-piano path[data-key="60"]').getAttribute("fill") === "rgba(100,95,244,0.4980392156862745)"`, { what: "middle C lit" });
  // Dragging on to D lets C go and presses D.
  await page.mouse("mouseMoved", white(1), top + 90, { buttons: 1 });
  await waitForMessage(page, "off 60,64,67");
  await waitForMessage(page, "on 62,66,69 D4,F#Gb4,A4");
  await page.mouse("mouseReleased", white(1), top + 90);
  await waitForMessage(page, "off 62,66,69");
});

test("the IDE's palettes follow the selection and the windows without asking", { skip }, async () => {
  // PUB-1, PUB-6, PUB-7: each palette subscribes and is told after the
  // script that changed something; none of them polls.
  const page = await pageWith(`
global gAlign, gText, gWin, gNames, gBefore
create button "A"
set the rect of button "A" to 40,20,120,44
create field "F"
set the rect of field "F" to 40,60,200,90
put "hello world" into field "F"
xtShowPalette "align", "Align & Distribute Objects"
xtShowPalette "text", "TextPalette"
xtShowPalette "windows", "Window Manager"
put the long id of card 1 of stack "Align & Distribute Objects" into gAlign
put the long id of card 1 of stack "TextPalette" into gText
put the long id of card 1 of stack "Window Manager" into gWin
put "Btn Selection,tpSelInfo,F" into gNames
set the script of card 1 of stack id 1 to "function standIn; global gWin; repeat with i = 1 to the number of graphics of gWin; if the label of graphic i of gWin is the short name of stack id 1 then return the rect of graphic i of gWin; end repeat; return empty; end standIn" & return & ¬
  "on step1; global gAlign, gNames; put the label of button (item 1 of gNames) of gAlign; select char 1 to 5 of field (item 3 of gNames) of card 1 of stack id 1; send step2 to me in 300 milliseconds; end step1" & return & ¬
  "on step2; global gText, gNames, gBefore; put field (item 2 of gNames) of gText; put standIn() into gBefore; set the topLeft of stack id 1 to 30,30; send step3 to me in 300 milliseconds; end step2" & return & ¬
  "on step3; global gBefore; put (standIn() is not gBefore) and (standIn() is not empty); put the number of lines of the pendingMessages && word 1 of the pendingMessages; end step3"
select button "A" of card 1 of stack id 1
send "step1" to card 1 of stack id 1 in 300 milliseconds
`);
  await waitForMessage(page, 'button "A"');
  await waitForMessage(page, 'field "F" - chars 1 to 5');
  await waitForMessage(page, "true");
  // No palette has a timer waiting: nothing asks again later.
  await waitForMessage(page, "0 ");
});

test("the Text Palette styles the text or the fields selected in another stack", { skip }, async () => {
  // STY-11, STY-12, PRP-15: the palette keeps what is selected as text, and
  // the names of the properties it sets in a variable.
  const page = await pageWith(`
global gText
create stack "Work"
set the rect of stack "Work" to 60,220,400,420
create field "F" in card 1 of stack "Work"
set the rect of field "F" of card 1 of stack "Work" to 20,20,240,90
put "hello world" into field "F" of card 1 of stack "Work"
xtShowPalette "text", "TextPalette"
set the topLeft of stack "TextPalette" to 30,40
put the long id of card 1 of stack "TextPalette" into gText
select char 1 to 5 of field "F" of card 1 of stack "Work"
set the script of card 1 of stack id 1 to "on tell" & return & ¬
  "global gText, gStep" & return & ¬
  "put the long id of field 1 of card 1 of stack " & quote & "Work" & quote & " into f" & return & ¬
  "put the textStyle of (" & quote & "char 1 to 5 of " & quote & " & f) & slash & the textStyle of f & slash & the textSize of f into tNow" & return & ¬
  "put tNow" & return & ¬
  "if tNow is " & quote & "bold,italic//" & quote & " and gStep is empty then" & return & ¬
  "put 1 into gStep" & return & "select f" & return & "end if" & return & ¬
  "if tNow is " & quote & "bold,italic/underline/" & quote & " then send " & quote & "menuPick 24" & quote & " to button " & quote & "tpSize" & quote & " of gText" & return & ¬
  "send " & quote & "tell" & quote & " to me in 100 milliseconds" & return & "end tell"
send "tell" to card 1 of stack id 1 in 100 milliseconds
put "ready"
`);
  await waitForMessage(page, "ready");
  const info = `(() => { const e = document.querySelector('[data-name="tpSelInfo"]'); return e?.value ?? e?.textContent ?? ""; })()`;
  const chosen = (test, what) => page.waitFor(`${test}.test(${info})`, { what });
  await chosen("/chars 1 to 5/", "the palette shows the chunk");
  await page.click('[data-name="tpBold"]');
  await waitForMessage(page, "bold//");
  // The text is still selected, so the next click styles it too.
  await chosen("/chars 1 to 5/", "the palette still shows the chunk");
  await page.click('[data-name="tpItalic"]');
  await waitForMessage(page, "bold,italic//");
  // The field itself: its own style, which its text without one follows.
  await chosen("/^(?!.*chars).*F/", "the palette shows the field");
  await page.click('[data-name="tpUnderline"]');
  await waitForMessage(page, "bold,italic/underline/24");
  if (process.env.XT_SHOT) {
    const { data } = await page.send("Page.captureScreenshot", { format: "png" });
    writeFileSync(`${process.env.XT_SHOT}-palette.png`, Buffer.from(data, "base64"));
  }
  const look = await page.eval(`[...document.querySelectorAll('[data-name="F"] span')].map((s) => { const c = getComputedStyle(s); return [s.textContent, c.fontWeight, c.fontStyle, c.textDecorationLine, c.fontSize].join(" "); })`);
  assert.deepEqual(look, ["hello 700 italic none 24px", " world 400 normal underline 24px"]);
});

test("the Text Palette's size menu sets the size picked, shows it, and opens there", { skip }, async () => {
  // MNU-51: 9 chose the ninth size, 20, and 24 none at all.
  const page = await pageWith(`
create stack "Work"
set the rect of stack "Work" to 60,220,400,420
create field "F" in card 1 of stack "Work"
set the rect of field "F" of card 1 of stack "Work" to 20,20,240,90
put "hello world" into field "F" of card 1 of stack "Work"
xtShowPalette "text", "TextPalette"
set the topLeft of stack "TextPalette" to 30,40
select char 1 to 5 of field "F" of card 1 of stack "Work"
put "ready"
`);
  await waitForMessage(page, "ready");
  const button = '[data-name="tpSize"]';
  await page.waitFor(`/chars 1 to 5/.test(document.querySelector('[data-name="tpSelInfo"]')?.value)`, { what: "the selection" });
  for (const size of ["24", "9", "36"]) {
    await page.click(button);
    await page.waitFor(`document.querySelector(".xt-menu-item")`, { what: "the menu" });
    // The size is out of sight: scrolled to, as by hand.
    await page.eval(`[...document.querySelectorAll(".xt-menu-item")].find((i) => i.textContent === "${size}").scrollIntoView({ block: "center" })`);
    await page.click({ selector: ".xt-menu-item", text: size });
    await page.waitFor(`document.querySelector('${button}').textContent === "${size}"`, { what: `the button at ${size}` });
    await page.waitFor(`[...document.querySelectorAll('[data-name="F"] span')].some((s) => s.textContent === "hello" && getComputedStyle(s).fontSize === "${size}px")`, { what: `text of size ${size}` });
    await page.click(button);
    await page.waitFor(`document.activeElement?.textContent === "${size}" && document.activeElement.matches(".xt-menu-item")`, { what: `the menu open at ${size}` });
    await page.key("Escape");
    await page.waitFor(`!document.querySelector(".xt-menu-item")`, { what: "the menu closed" });
  }
  assert.deepEqual(await consoleLines(page), []);
});

test("the Window Manager's screens and stand-ins keep a thin flat edge, whatever the template says", { skip }, async () => {
  // WIN-44: the Tools palette's widths reach new graphics through the
  // templateGraphic; the palette's own small shapes keep one pixel, flat.
  const page = await pageWith(`set the lineSize of the templateGraphic to 9
set the showBorder of the templateGraphic to true
set the threeD of the templateGraphic to true
xtShowPalette "windows", "Window Manager"
put the long id of card 1 of stack "Window Manager" into tWin
put empty into tSeen
repeat with i = 1 to the number of graphics of tWin
  get the short name of graphic i of tWin
  if word 1 of it is not "Screen" and word 1 of it is not "Stand-in" then next repeat
  put the lineSize of graphic i of tWin & "/" & the showBorder of graphic i of tWin & "/" & the threeD of graphic i of tWin & return after tSeen
end repeat
put "edges:" && (the number of graphics of tWin > 0) && (tSeen contains "9/") && (tSeen contains "true")`);
  await waitForMessage(page, "edges: true false false");
});

test("a group scrolls, the pointer's place in a field's text, and the focused control", { skip }, async () => {
  // SCL-3: a group with a scrollbar scrolls on the page and tells the
  // engine; EVT-19: the mouseText under the pointer; EVT-20: the
  // focusedObject follows a click into a field.
  const page = await pageWith(`
create group "G"
set the lockLoc of group "G" to true
set the rect of group "G" to 20,20,220,120
create button "Far" in group "G"
set the rect of button "Far" to 30,300,110,324
set the vScrollbar of group "G" to true
create field "F"
set the rect of field "F" to 240,20,440,60
set the lockText of field "F" to true
put "alpha beta gamma" into field "F"
create field "T"
set the rect of field "T" to 240,80,440,110
set the script of this card to "on report; put the vScroll of group 1 & comma & the mouseText & comma & the short name of the focusedObject; send report to me in 200 milliseconds; end report"
send report to this card in 200 milliseconds
`);
  const group = '[data-name="G"]';
  assert.equal(await page.eval(`getComputedStyle(document.querySelector('${group}')).overflowY`), "scroll");
  await page.eval(`document.querySelector('${group}').scrollTop = 60`);
  await page.click('[data-name="T"]');
  // A point over the word "gamma", found with the browser's own measure.
  const [x, y] = JSON.parse(await page.eval(`JSON.stringify((() => { const el = document.querySelector('[data-name="F"]'); const r = el.getBoundingClientRect(); const y = r.top + 12; for (let x = r.left + 2; x < r.right; x += 1) { const p = document.caretPositionFromPoint(x, y); if (p?.offsetNode === el && p.offset >= 13) return [x, y]; } return [r.left + 4, y]; })())`));
  await page.send("Input.dispatchMouseEvent", { type: "mouseMoved", x, y });
  await waitForMessage(page, "60,gamma,T");
});

test("a group scrolls past what it holds", { skip }, async () => {
  // GRP-9: down it is free, across it has a scrollbar.
  const page = await pageWith(`
create group "G"
set the lockLoc of group "G" to true
set the rect of group "G" to 20,20,220,120
create button "B" in group "G"
set the rect of button "B" to 30,30,400,54
set the unboundedVScroll of group "G" to true
set the vScroll of group "G" to -50
set the hScrollbar of group "G" to true
set the script of this card to "on report; put the hScroll of group 1 & comma & the vScroll of group 1; send report to me in 200 milliseconds; end report"
send report to this card in 200 milliseconds
`);
  await waitForMessage(page, "0,-50");
  const down = `document.querySelector('[data-name="B"]').getBoundingClientRect().top - document.querySelector('[data-name="G"]').getBoundingClientRect().top`;
  assert.equal(Math.round(await page.eval(down)), 60);
  await page.eval(`document.querySelector('[data-name="G"]').scrollLeft = 40`);
  await waitForMessage(page, "40,-50");
  assert.equal(Math.round(await page.eval(down)), 60);
});

test("a see-through group's scrollbar is pressed and dragged, and its empty inside lets clicks through (SCL-6)", { skip }, async () => {
  const page = await pageWith(`create button "Under"
set the rect of button "Under" to 20,20,220,220
set the script of button "Under" to "on mouseUp; put the short name of me into field 1; end mouseUp"
create group "G"
set the lockLoc of group "G" to true
set the rect of group "G" to 20,20,220,220
set the vScrollbar of group "G" to true
set the scrollbarWidth of group "G" to 16
create button "In" in group "G"
set the rect of button "In" to 30,500,90,530
create field "Said"
set the rect of field "Said" to 240,20,340,50
set the script of this card to "on mouseDown; put the target into field 1; end mouseDown"
hide message box
put "ready"`);
  await waitForMessage(page, "ready");
  const group = `document.querySelector('[data-name="G"]')`;
  const r = await page.eval(`(() => { const g = ${group}, r = g.getBoundingClientRect(); return { left: r.left, right: r.right, top: r.top, bar: g.offsetWidth - g.clientWidth }; })()`);
  assert.equal(r.bar, 16);
  const mouse = (type, x, y, buttons = 0) => page.send("Input.dispatchMouseEvent", { type, x, y, button: "left", buttons, clickCount: 1 });
  // A press with no move before it, as in a window that is behind.
  const x = r.right - 8;
  await mouse("mousePressed", x, r.top + 15, 1);
  for (let i = 1; i <= 5; i++) await mouse("mouseMoved", x, r.top + 15 + i * 10, 1);
  await mouse("mouseReleased", x, r.top + 65);
  await page.waitFor(`${group}.scrollTop > 40`, { what: "the group scrolled by its thumb" });
  const said = `(document.querySelector('[data-name="Said"]').value ?? document.querySelector('[data-name="Said"]').textContent)`;
  assert.equal(await page.eval(said), "", "no mouse messages from its bar");
  await page.send("Input.dispatchMouseEvent", { type: "mouseMoved", x: r.left + 100, y: r.top + 60 });
  await mouse("mousePressed", r.left + 100, r.top + 60, 1);
  await mouse("mouseReleased", r.left + 100, r.top + 60);
  await page.waitFor(`${said} === "Under"`, { what: "the button beneath clicked" });
});

test("a selection begun in a field stops at its edge, and the screen isn't page text", { skip }, async () => {
  // SEL-13.
  const page = await pageWith(`
create field "F"
set the rect of field "F" to 20,20,220,60
set the lockText of field "F" to true
set the htmlText of field "F" to "<p><b>bold</b> and plain</p>"
put "ready"
`);
  await waitForMessage(page, "ready");
  assert.equal(await page.eval(`getComputedStyle(document.querySelector(".xt-screen")).userSelect`), "none");
  const kept = await page.eval(`new Promise((done) => {
    const field = document.querySelector('[data-name="F"]');
    const sel = document.getSelection();
    const text = document.createTreeWalker(field, NodeFilter.SHOW_TEXT).nextNode();
    sel.setBaseAndExtent(text, 1, document.body, document.body.childNodes.length);
    setTimeout(() => done(field.contains(sel.focusNode) && !sel.isCollapsed), 100);
  })`);
  assert.equal(kept, true);
});

test("grab me in a mouseDown handler moves the control with the pointer", { skip }, async () => {
  // EVT-21.
  const page = await pageWith(`
create button "B"
set the rect of button "B" to 20,20,100,44
set the script of button "B" to "on mouseDown; grab me; end mouseDown" & return & "on mouseUp; put the topLeft of me; end mouseUp"
set the script of this card to "on report; put the topLeft of button 1; end report"
put "ready"
`);
  await waitForMessage(page, "ready");
  const [x, y] = JSON.parse(await page.eval(`JSON.stringify((({ left, top, width, height }) => [left + width / 2, top + height / 2])(document.querySelector('[data-name="B"]').getBoundingClientRect()))`));
  const mouse = (type, at, buttons) => page.send("Input.dispatchMouseEvent", { type, x: at[0], y: at[1], button: "left", buttons, clickCount: 1 });
  await mouse("mousePressed", [x, y], 1);
  await page.waitFor(`document.querySelector('[data-name="B"]')?.dataset.grabbed === "true"`, { what: "the button grabbed" });
  for (let i = 1; i <= 5; i++) await mouse("mouseMoved", [x + i * 10, y + i * 6], 1);
  await mouse("mouseReleased", [x + 50, y + 30], 0);
  await page.waitFor(`!document.querySelector('[data-name="B"]')?.dataset.grabbed`, { what: "the grab over" });
  await page.eval(`void 0`);
  await page.waitFor(`(() => { const r = document.querySelector('[data-name="B"]').getBoundingClientRect(); const c = document.querySelector(".xt-card").getBoundingClientRect(); return Math.round(r.left - c.left) === 70 && Math.round(r.top - c.top) === 50; })()`, { what: "the button where it was let go" });
});

test("links are drawn in their stack's link colors, and visited ones change", { skip }, async () => {
  // STY-10.
  const page = await pageWith(`
create field "F"
set the rect of field "F" to 20,20,320,60
set the lockText of field "F" to true
set the htmlText of field "F" to "<p>see <a>here</a> now</p>"
set the textStyle of word 2 of field "F" to "link"
set the linkColor of this stack to "0,128,0"
set the linkVisitedColor of this stack to "128,0,128"
set the underlineLinks of this stack to false
set the script of field "F" to "on linkClicked w; put w; end linkClicked"
put "ready"
`);
  await waitForMessage(page, "ready");
  const link = `document.querySelector('[data-name="F"] [data-link]')`;
  const look = () => page.eval(`(() => { const s = getComputedStyle(${link}); return s.color + "|" + s.textDecorationLine; })()`);
  assert.equal(await look(), "rgb(0, 128, 0)|none");
  await page.click('[data-name="F"] [data-link]');
  await waitForMessage(page, "here");
  await page.waitFor(`getComputedStyle(${link}).color === "rgb(128, 0, 128)"`, { what: "the visited color" });
});

test("Help > About libreXTalk shows the version, the logo, and the axolotl", { skip }, async () => {
  // IDE-21.
  const page = await pageWith(`
xtShowAbout
put (line 2 of field "Version" of stack "About libreXTalk" is ("Version" && the version)) & "," & the mode of stack "About libreXTalk"
put the last line of field "Version" of stack "About libreXTalk"
`);
  await waitForMessage(page, "true,3");
  await waitForMessage(page, "© 2026 Paul McClernan and contributors");
  await page.waitFor(`[...document.querySelectorAll('[data-name="Logo"], [data-name="Axolotl"]')].length === 2`, { what: "the logo and the axolotl" });
  if (process.env.XT_SHOT) {
    await new Promise((r) => setTimeout(r, 800));
    const { data } = await page.send("Page.captureScreenshot", { format: "png" });
    writeFileSync(`${process.env.XT_SHOT}-about.png`, Buffer.from(data, "base64"));
  }
});

test("a disabled control of any kind is drawn at half its strength", { skip }, async () => {
  // DIS-1 (maintainer, 2026-12-22).
  const page = await pageWith(`
repeat for each item tKind in "button,field,scrollbar,graphic,image,group"
  do "create" && tKind && quote & "On" && tKind & quote
  do "create" && tKind && quote & "Off" && tKind & quote
  do "set the disabled of" && tKind && quote & "Off" && tKind & quote && "to true"
end repeat
put "drawn"
`);
  await waitForMessage(page, "drawn");
  const opacity = (name) => page.eval(`getComputedStyle(document.querySelector('.xt-part[data-name="${name}"]')).opacity`);
  for (const kind of ["button", "field", "scrollbar", "graphic", "image", "group"]) {
    assert.equal(await opacity(`On ${kind}`), "1", kind);
    assert.equal(await opacity(`Off ${kind}`), "0.5", kind);
  }
});

test("the IDE's palettes in the ide folder open, and Align & Distribute lines objects up", { skip }, async () => {
  // IDE-20: each opens from its file as a palette, with no errors; the
  // Align & Distribute palette works on the selected objects.
  const page = await pageWith(`
create button "A"
set the rect of button "A" to 40,20,120,44
create button "B"
set the rect of button "B" to 70,60,150,84
xtShowPalette "align", "Align & Distribute Objects"
xtShowPalette "text", "TextPalette"
xtShowPalette "windows", "Window Manager"
put the mode of stack "Align & Distribute Objects", the mode of stack "TextPalette", the mode of stack "Window Manager" into tStyles
select button "A" of card 1 of stack id 1 and button "B" of card 1 of stack id 1
dispatch "paletteDo" to card 1 of stack "Align & Distribute Objects" with "left"
put tStyles & "/" & the left of button "A" of card 1 of stack id 1 & "," & the left of button "B" of card 1 of stack id 1
`);
  await waitForMessage(page, "4,4,4/40,40");
  if (process.env.XT_SHOT) {
    await new Promise((r) => setTimeout(r, 800));
    const { data } = await page.send("Page.captureScreenshot", { format: "png" });
    writeFileSync(`${process.env.XT_SHOT}-ide-palettes.png`, Buffer.from(data, "base64"));
  }
  const errors = (await consoleLines(page)).filter((line) => /error/i.test(line));
  assert.deepEqual(errors, []);
});

test("the Environment Viewer shows the open stacks as a tree, and a click on a row selects its object", { skip }, async () => {
  // EVW-1, EVW-2, EVW-6: opened from its file as a palette; the stacks
  // are unfolded; a click on a card's row unfolds it and goes there, and
  // a click on a control's row selects it for editing.
  const page = await pageWith(`
create button "Alpha"
set the rect of button "Alpha" to 40,20,120,44
xtShowEnvironment
put the mode of stack "Environment Viewer" into tMode
put "viewer" && tMode
`);
  await waitForMessage(page, "viewer 4");
  const rowWith = (text) => page.eval(`(() => { const rows = [...document.querySelectorAll('[data-name="Tree"] .xt-list-row')]; const row = rows.find((r) => r.textContent.includes(${JSON.stringify(text)})); return row ? row.dataset.line : ""; })()`);
  await page.waitFor(`[...document.querySelectorAll('[data-name="Tree"] .xt-list-row')].some((r) => r.textContent.includes("card 1"))`, { what: "the tree" });
  const card = await rowWith("card 1");
  await page.click(`[data-name="Tree"] .xt-list-row[data-line="${card}"]`);
  await page.waitFor(`[...document.querySelectorAll('[data-name="Tree"] .xt-list-row')].some((r) => r.textContent.includes('button "Alpha"'))`, { what: "the card unfolded" });
  await new Promise((r) => setTimeout(r, 900));
  const button = await rowWith('button "Alpha"');
  await page.click(`[data-name="Tree"] .xt-list-row[data-line="${button}"]`);
  await page.waitFor(`/button id \\d+ of card id \\d+/.test(document.querySelector('[data-name="Details"]')?.value ?? "")`, { what: "the details" });
  // EVW-3: the Environment tab shows the engine's side, with the message
  // path of the object chosen.
  if (process.env.XT_SHOT) {
    await new Promise((r) => setTimeout(r, 600));
    const { data } = await page.send("Page.captureScreenshot", { format: "png" });
    writeFileSync(`${process.env.XT_SHOT}-environment.png`, Buffer.from(data, "base64"));
  }
  await new Promise((r) => setTimeout(r, 900));
  await page.eval(`[...document.querySelectorAll('[data-name="View"] .xt-tab')].find((t) => t.textContent.includes("Environment")).click()`);
  await page.waitFor(`[...document.querySelectorAll('[data-name="Tree"] .xt-list-row')].some((r) => r.textContent.includes("message path"))`, { what: "the Environment view" });
  await page.waitFor(`[...document.querySelectorAll('[data-name="Tree"] .xt-list-row')].some((r) => r.textContent.includes("the engine"))`, { what: "the message path unfolded" });
  const errors = (await consoleLines(page)).filter((line) => /error/i.test(line));
  assert.deepEqual(errors, []);
  if (process.env.XT_SHOT) {
    await new Promise((r) => setTimeout(r, 600));
    const { data } = await page.send("Page.captureScreenshot", { format: "png" });
    writeFileSync(`${process.env.XT_SHOT}-environment-engine.png`, Buffer.from(data, "base64"));
  }
});

test("the Environment Viewer lists a stack's sounds and movies, describes them, and plays them", { skip }, async () => {
  // EVW-7: the clips are under "media"; choosing one says what it holds;
  // Play plays an audioClip and a videoClip alike, and stops on a second
  // click. The stack played from needn't be the current one.
  const page = await pageWith(`
function le pN, pCount
  local t
  repeat pCount times
    put numToByte(pN mod 256) after t
    put pN div 256 into pN
  end repeat
  return t
end le
create audioClip "Tone"
put "RIFF" & le(36 + 80000, 4) & "WAVEfmt " & le(16, 4) & le(1, 2) & le(1, 2) & le(8000, 4) & le(8000, 4) & le(1, 2) & le(8, 2) & "data" & le(80000, 4) into tWav
put numToByte(128) into tQuiet
repeat until length(tQuiet) >= 80000
  put tQuiet & tQuiet into tQuiet
end repeat
put byte 1 to 80000 of tQuiet after tWav
set the text of audioClip "Tone" to tWav
create videoClip "Intro"
set the text of videoClip "Intro" to tWav
create videoClip "Hollow"
xtShowEnvironment
put "viewer up"
`);
  await waitForMessage(page, "viewer up");
  const rows = `[...document.querySelectorAll('[data-name="Tree"] .xt-list-row')]`;
  const details = `(document.querySelector('[data-name="Details"]')?.value ?? "")`;
  const choose = async (text) => {
    await page.waitFor(`${rows}.some((r) => r.textContent.includes(${JSON.stringify(text)}))`, { what: `the row ${text}` });
    const line = await page.eval(`${rows}.find((r) => r.textContent.includes(${JSON.stringify(text)})).dataset.line`);
    await page.click(`[data-name="Tree"] .xt-list-row[data-line="${line}"]`);
    // Two clicks close together would be a double-click.
    await new Promise((r) => setTimeout(r, 900));
  };
  await page.eval(WATCH_SOUNDS);
  await choose("media");
  await choose('audioClip "Tone"');
  await page.waitFor(`${details}.includes("8000 samples a second, 10 seconds")`, { what: "the sound's details" });
  await page.click('[data-name="Play"]');
  await page.waitFor(`window.__played.length === 1`, { what: "the sound playing" });
  await new Promise((r) => setTimeout(r, 900));
  await page.click('[data-name="Play"]');
  await page.waitFor(`window.__played[0].paused`, { what: "the sound stopped" });
  await choose('videoClip "Intro"');
  await page.click('[data-name="Play"]');
  await page.waitFor(`window.__played.length === 2`, { what: "the movie's sound playing" });
  await new Promise((r) => setTimeout(r, 900));
  await page.click('[data-name="Play"]');
  await page.waitFor(`window.__played[1].paused`, { what: "the movie stopped" });
  // One that can't be played says why.
  await choose('videoClip "Hollow"');
  await page.waitFor(`${details}.includes("nothing in it yet")`, { what: "the empty clip's details" });
  await page.click('[data-name="Play"]');
  await page.waitFor(`${details}.includes("has no sound yet")`, { what: "why it can't play" });
  if (process.env.XT_SHOT) {
    await choose('audioClip "Tone"');
    const { data } = await page.send("Page.captureScreenshot", { format: "png" });
    writeFileSync(`${process.env.XT_SHOT}-environment-media.png`, Buffer.from(data, "base64"));
  }
  const errors = (await consoleLines(page)).filter((line) => /error/i.test(line));
  assert.deepEqual(errors, []);
});

test("the Inspector shows a clip and a stack chosen in the Environment Viewer, and a linked clip plays", { skip }, async () => {
  // EVW-9, IDE-25: clips and stacks can't be selected as controls are, so
  // the viewer gives them to the Inspector. MED-5: a clip with a filename
  // and no text plays the file.
  const page = await pageWith(`
create button "Alpha"
create audioClip "Tone"
put "RIFF" & numToByte(44) & numToByte(0) & numToByte(0) & numToByte(0) & "WAVEfmt " into tWav
repeat for each item n in "16,0,0,0,1,0,1,0,64,31,0,0,64,31,0,0,1,0,8,0"
  put numToByte(n) after tWav
end repeat
put "data" & numToByte(8) & numToByte(0) & numToByte(0) & numToByte(0) & "abcdefgh" after tWav
put tWav into url "binfile:tone.wav"
set the filename of audioClip "Tone" to "tone.wav"
xtShowInspector
xtShowEnvironment
set the topLeft of stack "Environment Viewer" to 10,60
set the topLeft of stack "Inspector" to 420,60
put "viewer up"
`);
  await waitForMessage(page, "viewer up");
  const rows = `[...document.querySelectorAll('[data-name="Tree"] .xt-list-row')]`;
  const choose = async (text) => {
    await page.waitFor(`${rows}.some((r) => r.textContent.includes(${JSON.stringify(text)}))`, { what: `the row ${text}` });
    const line = await page.eval(`${rows}.find((r) => r.textContent.includes(${JSON.stringify(text)})).dataset.line`);
    await page.click(`[data-name="Tree"] .xt-list-row[data-line="${line}"]`);
    // Two clicks close together would be a double-click.
    await new Promise((r) => setTimeout(r, 900));
  };
  const titled = (text) => page.waitFor(`[...document.querySelectorAll(".xt-title")].some((t) => t.textContent === ${JSON.stringify(text)})`, { what: `the title ${text}` });
  await page.eval(WATCH_SOUNDS);
  await choose("media");
  await choose('audioClip "Tone"');
  await titled('Inspector: audioClip "Tone"');
  await page.waitFor(`[...document.querySelectorAll('[data-name^="v"]')].some((f) => (f.value ?? f.textContent).trim() === "tone.wav")`, { what: "the filename row" });
  await page.waitFor(`(document.querySelector('[data-name="Details"]')?.value ?? "").includes("linked to tone.wav")`, { what: "where it is linked" });
  await page.click('[data-name="Play"]');
  await page.waitFor(`window.__played.length === 1`, { what: "the linked sound playing" });
  if (process.env.XT_SHOT) {
    const { data } = await page.send("Page.captureScreenshot", { format: "png" });
    writeFileSync(`${process.env.XT_SHOT}-inspect-clip.png`, Buffer.from(data, "base64"));
  }
  await choose("Untitled");
  await titled('Inspector: stack "Untitled"');
  const errors = (await consoleLines(page)).filter((line) => /error/i.test(line));
  assert.deepEqual(errors, []);
});

test("an image linked to a file the page holds is shown, and embed and reference go back and forth", { skip }, async () => {
  // MED-7 to MED-9, with the real picture reader: a PNG and an SVG file a
  // script wrote are found by an image's filename, as a player finds its.
  const png = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==";
  const page = await pageWith(`
put base64Decode("${png}") into url "binfile:dot.png"
put "<svg xmlns='http://www.w3.org/2000/svg' width='7' height='5'><rect width='7' height='5'/></svg>" into url "binfile:box.svg"
create image "Dot"
embed image "Dot" from file "dot.png"
put "embedded" && (the text of image "Dot" is url "binfile:dot.png") && (the filename of image "Dot" is empty)
reference image "Dot" from file "dot.png"
put "linked" && (the text of image "Dot" is empty) && the filename of image "Dot"
create image "Box"
reference image "Box" from file "box.svg"
create image "Kept"
set the filename of image "Kept" to "dot.png"
embed image "Kept"
put "kept" && (the text of image "Kept" is url "binfile:dot.png")
try
  reference image "Kept" from file "none.png"
catch tError
  put "refused" && (the text of image "Kept" is not empty)
end try
`);
  for (const text of ["embedded true true", "linked true dot.png", "kept true", "refused true"]) await waitForMessage(page, text);
  for (const [name, width] of [["Dot", 1], ["Box", 7], ["Kept", 1]]) {
    await page.waitFor(`document.querySelector('img[data-name="${name}"]')?.naturalWidth === ${width}`, { what: `the picture of ${name}` });
  }
  const errors = (await consoleLines(page)).filter((line) => /error/i.test(line));
  assert.deepEqual(errors, []);
});

test("the Environment Viewer replaces a clip's sound from a file", { skip }, async () => {
  // EVW-8: Replace asks for a file; Cancel and a file of the wrong kind
  // change nothing; a sound takes the old one's place under the same name.
  const page = await pageWith(`
create audioClip "Tone"
set the text of audioClip "Tone" to "ID3 the old sound"
xtShowEnvironment
put "viewer up"
`);
  await waitForMessage(page, "viewer up");
  const rows = `[...document.querySelectorAll('[data-name="Tree"] .xt-list-row')]`;
  const details = `(document.querySelector('[data-name="Details"]')?.value ?? "")`;
  const choose = async (text) => {
    await page.waitFor(`${rows}.some((r) => r.textContent.includes(${JSON.stringify(text)}))`, { what: `the row ${text}` });
    const line = await page.eval(`${rows}.find((r) => r.textContent.includes(${JSON.stringify(text)})).dataset.line`);
    await page.click(`[data-name="Tree"] .xt-list-row[data-line="${line}"]`);
    // Two clicks close together would be a double-click.
    await new Promise((r) => setTimeout(r, 900));
  };
  const asking = `document.querySelector('dialog[open] input[type="file"]')`;
  // The system's file picker can't be used here, so the file is put in the
  // dialog's own file input, as the picker would.
  const pick = async (name, bytes) => {
    await page.click('[data-name="Replace"]');
    await page.waitFor(`!!${asking}`, { what: "the file dialog" });
    await page.eval(`{ const files = new DataTransfer(); files.items.add(new File([new Uint8Array(${JSON.stringify([...bytes])})], ${JSON.stringify(name)}));
      const input = ${asking}; input.files = files.files; input.dispatchEvent(new Event("change")); 1 }`);
  };
  // With no clip chosen, no file is asked for.
  await page.click('[data-name="Replace"]');
  await new Promise((r) => setTimeout(r, 300));
  assert.equal(await page.eval(`!!${asking}`), false);
  await choose("media");
  await choose('audioClip "Tone"');
  await page.waitFor(`${details}.includes("MP3, 17 bytes")`, { what: "the old sound's details" });
  await page.click('[data-name="Replace"]');
  await page.waitFor(`!!${asking}`, { what: "the file dialog" });
  await page.click({ selector: "dialog[open] button", text: "Cancel" });
  await page.waitFor(`!${asking}`, { what: "the dialog closed" });
  await pick("intro.mp4", Buffer.from("\0\0\0\x20ftypisom-movie", "latin1"));
  await page.waitFor(`document.querySelector("dialog[open]")?.textContent.includes("is a movie, and an audioClip holds a sound")`, { what: "why it was refused" });
  await page.click({ selector: "dialog[open] button", text: "OK" });
  await page.waitFor(`!document.querySelector("dialog[open]")`, { what: "the message closed" });
  assert.ok(await page.eval(`${details}.includes("MP3, 17 bytes")`));
  // An AU file of 80,000 16-bit samples: kept as WAV, as import does.
  const au = Buffer.alloc(24 + 160000);
  au.write(".snd", 0, "latin1");
  [24, 160000, 3, 8000, 1].forEach((n, i) => au.writeUInt32BE(n, 4 + 4 * i));
  await pick("beep.au", au);
  await page.waitFor(`${details}.includes("WAV, 160044 bytes") && ${details}.includes("8000 samples a second, 10 seconds")`, { what: "the new sound's details" });
  // Replaced while it plays, the old sound stops.
  await page.eval(WATCH_SOUNDS);
  await page.click('[data-name="Play"]');
  await page.waitFor(`window.__played.length === 1`, { what: "the sound playing" });
  await pick("song.mp3", Buffer.from("ID3 another"));
  await page.waitFor(`${details}.includes("MP3, 11 bytes")`, { what: "the second new sound's details" });
  await page.waitFor(`window.__played[0].paused`, { what: "the old sound stopped" });
  if (process.env.XT_SHOT) {
    const { data } = await page.send("Page.captureScreenshot", { format: "png" });
    writeFileSync(`${process.env.XT_SHOT}-environment-replace.png`, Buffer.from(data, "base64"));
  }
  const errors = (await consoleLines(page)).filter((line) => /error/i.test(line));
  assert.deepEqual(errors, []);
});

test("a palette button's hover border redraws only that button, and one click aligns", { skip }, async () => {
  // WIN-43: a part that changed alone is drawn alone, so the other windows
  // keep their elements; WIN-42: the palette's click isn't lost to the
  // redraw that brings it forward.
  const page = await pageWith(`
create button "A"
set the rect of button "A" to 40,120,120,144
create button "B"
set the rect of button "B" to 70,160,150,184
xtShowPalette "align", "Align & Distribute Objects"
set the topLeft of stack "Align & Distribute Objects" to 400,100
choose pointer tool
select button "A" of card 1 of stack id 1 and button "B" of card 1 of stack id 1
put "set up"`);
  await waitForMessage(page, "set up");
  await page.waitFor(`document.querySelector('[data-name="Btn Align Left"]')`, { what: "the palette" });
  const center = async (name) => JSON.parse(await page.eval(`JSON.stringify((({ left, top, width, height }) => [left + width / 2, top + height / 2])(document.querySelector('[data-name="${name}"]').getBoundingClientRect()))`));
  await page.eval(`window.__kept = document.querySelector('[data-name="Btn Align Right"]')`);
  const [x, y] = await center("Btn Align Left");
  await page.send("Input.dispatchMouseEvent", { type: "mouseMoved", x, y });
  await page.waitFor(`document.querySelector('[data-name="Btn Align Left"]').style.borderStyle !== "none" && getComputedStyle(document.querySelector('[data-name="Btn Align Left"]')).borderTopWidth !== "0px"`, { what: "the hover border" });
  assert.equal(await page.eval(`window.__kept === document.querySelector('[data-name="Btn Align Right"]')`), true, "another button was drawn again");
  await page.send("Input.dispatchMouseEvent", { type: "mousePressed", x, y, button: "left", buttons: 1, clickCount: 1 });
  await page.send("Input.dispatchMouseEvent", { type: "mouseReleased", x, y, button: "left", buttons: 0, clickCount: 1 });
  await page.waitFor(`document.querySelector('[data-name="A"]').getBoundingClientRect().left === document.querySelector('[data-name="B"]').getBoundingClientRect().left`, { what: "aligned by one click" });
});



test("the Color Swatches palette's Gradients tab fills graphics by a click and by a drag", { skip }, async () => {
  // SWL-5, GSW-1: with nothing selected, a tile click gives its gradient
  // to the Tools palette's FILL, and Option-click there resets it to none
  // (its red slash); a tile dragged onto a graphic or a button gives it its
  // backGradient. The drag shows a copy of the tile (DRG-6).
  const page = await pageWith(`
set the topLeft of this stack to 720,160
create graphic "Box"
set the rect of graphic "Box" to 20,20,120,120
set the opaque of graphic "Box" to true
create button "Btn"
set the rect of button "Btn" to 160,20,260,60
open stack "tools.xtstack.html"
palette stack "Tools"
open stack "swatches.xtstack.html"
palette stack "Color Swatches"
dispatch "swatchesShowKind" to stack "Color Swatches" with "Gradients"
put ready
`);
  await waitForMessage(page, "ready");
  await page.click('[aria-label="Close Message Box"]');
  const layered = (name) => `[...document.querySelectorAll('[data-name="${name}"]')].some((e) => /url\\(/.test(e.style.backgroundImage + e.innerHTML))`;
  const slashed = `!document.querySelector('[data-name="sw slash fill"]').hidden`;
  assert.equal(await page.eval(layered("Box")), false);
  assert.equal(await page.eval(slashed), true);
  await page.waitFor(`!!document.querySelector('[data-name="gradient 6"]')`, { what: "the Gradients tab" });
  await page.click('[data-name="gradient 6"]');
  await page.waitFor(`${layered("sw color fill")} && !(${slashed})`, { what: "FILL showing the gradient" });
  const middle = (name) => page.eval(`(() => { const r = document.querySelector('[data-name="${name}"]').getBoundingClientRect(); return [r.left + r.width / 2, r.top + r.height / 2]; })()`);
  const dragTo = async (name) => {
    const [sx, sy] = await middle("gradient 3");
    const [bx, by] = await middle(name);
    await page.mouse("mousePressed", sx, sy);
    await page.mouse("mouseMoved", sx + 10, sy + 10, { buttons: 1 });
    await page.waitFor(`!!document.querySelector(".xt-drag-ghost.xt-drag-swatch")`, { what: "a copy of the tile following the pointer" });
    await page.mouse("mouseMoved", bx, by, { buttons: 1 });
    await page.mouse("mouseReleased", bx, by);
    await page.waitFor(layered(name), { what: `${name} filled by the drop` });
  };
  await dragTo("Box");
  await dragTo("Btn");
  // Option-click on FILL: none again, with its slash.
  const [fx, fy] = await middle("sw color fill");
  await page.mouse("mousePressed", fx, fy, { modifiers: 1 });
  await page.mouse("mouseReleased", fx, fy, { modifiers: 1 });
  await page.waitFor(`!(${layered("sw color fill")}) && ${slashed}`, { what: "FILL reset to none" });
});

test("the Tour shows an array in an Array Editor, and draws a path with the pen", { skip }, async () => {
  // TRV-1 on the Lists and dictionaries card; PEN-1 on the Paths card,
  // which goes back to Browse once the path is made.
  const file = join(dir, "tour-new.html");
  writeFileSync(file, pageHtml);
  const page = await browser.open(pathToFileURL(file).href);
  await page.waitFor(`document.querySelector(".xt-top .xt-title")?.textContent === "Tour"`, { what: "the Tour to open", timeout: 10000 });
  const settle = () => new Promise((r) => setTimeout(r, 800));
  // The Welcome card drawn and its script ready before the link is clicked:
  // a slow machine may still be opening the stack.
  await page.waitFor(`!!document.querySelector('.xt-top [data-link="Lists and dictionaries"]')`, { what: "the Welcome card's links" });
  await settle();
  await page.click(`.xt-top [data-link="Lists and dictionaries"]`);
  await page.waitFor(`!!document.querySelector('[data-name="Array Editor"]')`, { what: "the Lists card" });
  await settle();
  await page.click('[data-name="Array Editor"]');
  await page.waitFor(`/▸ languages/.test(document.querySelector('[data-name="Tree"]')?.innerText ?? "")`, { what: "the array in the editor" });
  // A second click hides it again.
  await page.click('[data-name="Array Editor"]');
  await page.waitFor(`!document.querySelector('[data-name="Tree"]')?.checkVisibility?.()`, { what: "the editor hidden" });
  const file2 = join(dir, "tour-pen.html");
  writeFileSync(file2, pageHtml);
  const pen = await browser.open(pathToFileURL(file2).href);
  await pen.waitFor(`document.querySelector(".xt-top .xt-title")?.textContent === "Tour"`, { what: "the Tour to open", timeout: 10000 });
  await pen.click(`.xt-top [data-link="Paths"]`);
  await pen.waitFor(`!!document.querySelector('[data-name="Draw with the pen"]')`, { what: "the Paths card" });
  await settle();
  await pen.click('[data-name="Draw with the pen"]');
  await pen.waitFor(`!!document.querySelector(".xt-top .xt-creating.xt-pen")`, { what: "the pen" });
  const card = JSON.parse(await pen.eval(`JSON.stringify(document.querySelector(".xt-top .xt-card").getBoundingClientRect())`));
  const at = (type, x, y) => pen.send("Input.dispatchMouseEvent", { type, x: card.x + x, y: card.y + y, button: type === "mouseMoved" ? "none" : "left", buttons: type === "mousePressed" ? 1 : 0, clickCount: 1 });
  // In the free strip below the Path field: a press on a control makes
  // nothing.
  for (const [x, y] of [[300, 262], [380, 262], [340, 292], [300, 262]]) {
    await at("mouseMoved", x, y);
    await at("mousePressed", x, y);
    await at("mouseReleased", x, y);
  }
  await pen.waitFor(`/The pen made: M300,262 L380,262 L340,292 L300,262 Z/.test((() => { const f = document.querySelector('[data-name="Path"]'); return f?.value ?? f?.innerText ?? ""; })())`, { what: "the path read back" });
  await pen.waitFor(`!document.querySelector(".xt-top .xt-creating")`, { what: "Browse again" });
});

test("the Tour's Fields card shows the field styles, a list field, and kinds made from fields", { skip }, async () => {
  // The Fields card: HyperCard's styles, a list field's clicked line, and a
  // pickList and dataSheet (TBL-5) made when the card first opens.
  const file = join(dir, "tour-fields.html");
  writeFileSync(file, pageHtml);
  const page = await browser.open(pathToFileURL(file).href);
  await page.waitFor(`document.querySelector(".xt-top .xt-title")?.textContent === "Tour"`, { what: "the Tour to open", timeout: 10000 });
  await page.click(`.xt-top [data-link="Fields"]`);
  await page.waitFor(`!!document.querySelector('[data-name="Pick"]') && !!document.querySelector('[data-name="Sheet"]')`, { what: "the kinds made" });
  for (const name of ["Transparent", "Opaque", "Rectangle", "Shadow", "Scrolling"]) {
    assert.ok(await page.eval(`!!document.querySelector('[data-name="${name}"]')`), name);
  }
  await new Promise((r) => setTimeout(r, 800));
  await page.waitFor(`/Cherries/.test(document.querySelector('[data-name="Pick"]')?.innerText ?? "") && /Alan/.test(document.querySelector('[data-name="Sheet"]')?.innerText ?? "")`, { what: "the kinds filled" });
  await page.click('[data-name="Pick"] [data-line="3"]');
  await page.waitFor(`/chosen lines: 3/.test(document.querySelector('[data-name="Field status"]')?.value ?? "")`, { what: "the pickList's row" });
  await new Promise((r) => setTimeout(r, 800));
  await page.click('[data-name="Fruit"] [data-line="2"]');
  await page.waitFor(`/clicked line 2 of a list field: Pears/.test(document.querySelector('[data-name="Field status"]')?.value ?? "")`, { what: "the clicked line" });
});

test("the Tour's Web card shows a video site's page in a webVideo", { skip }, async () => {
  // PLY-9: an address that is no site's page loads nothing (the tests stay
  // off the network); the webVideo takes the player's place all the same.
  const file = join(dir, "tour-webvideo.html");
  writeFileSync(file, pageHtml);
  const page = await browser.open(pathToFileURL(file).href);
  await page.waitFor(`document.querySelector(".xt-top .xt-title")?.textContent === "Tour"`, { what: "the Tour to open", timeout: 10000 });
  // The Welcome text scrolls; its last line has the link.
  await page.eval(`document.querySelector('.xt-top [data-link="Web"]').scrollIntoView({ block: "nearest" })`);
  await page.click(`.xt-top [data-link="Web"]`);
  await page.waitFor(`!!document.querySelector('[data-name="Video site"]')`, { what: "the Web card" });
  await new Promise((r) => setTimeout(r, 800));
  await page.click('[data-name="Video site"]');
  await page.waitFor(`document.querySelector("dialog input")`, { what: "the ask dialog" });
  await page.eval(`(() => { const i = document.querySelector("dialog input"); i.value = "https://example.invalid/not-a-video"; })()`);
  await page.click({ selector: "dialog button", text: "OK" });
  await page.waitFor(`!!document.querySelector('[data-name="Site video"]') && !document.querySelector('[data-name="Media"]')?.checkVisibility?.()`, { what: "the webVideo in the player's place" });
});

test("the Tour's data card asks JSON, an XML document, and a database", { skip }, async () => {
  // XML-8, DB-6.
  const file = join(dir, "tour-data.html");
  writeFileSync(file, pageHtml);
  const page = await browser.open(pathToFileURL(file).href);
  await page.waitFor(`document.querySelector(".xt-top .xt-title")?.textContent === "Tour"`, { what: "the Tour to open", timeout: 10000 });
  await page.eval(`document.querySelector('.xt-top [data-link="JSON, XML, databases"]').scrollIntoView({ block: "nearest" })`);
  await page.click(`.xt-top [data-link="JSON, XML, databases"]`);
  await page.waitFor(`!!document.querySelector('.xt-top [data-name="Ask XML"]')`, { what: "the card" });
  await new Promise((r) => setTimeout(r, 800));
  const found = `(() => { const f = document.querySelector('.xt-top [data-name="Found"]'); return f?.value ?? f?.innerText ?? ""; })()`;
  await page.click('.xt-top [data-name="Ask JSON"]');
  await page.waitFor(`${found}.includes("Older than 5: Tom")`, { what: "the JSON answer" });
  await page.click('.xt-top [data-name="Ask XML"]');
  await page.waitFor(`${found}.includes("//pet[@age > 5]: Tom")`, { what: "the XPath answer" });
  if (process.env.XT_SHOT) {
    const { data } = await page.send("Page.captureScreenshot", { format: "png" });
    writeFileSync(`${process.env.XT_SHOT}-tour-data.png`, Buffer.from(data, "base64"));
  }
  await page.click('.xt-top [data-name="Ask a database"]');
  // Without the database module, the card shows what the page says.
  await page.waitFor(`/Ada\\s+2[^]*Rex\\s+4[^]*Tom\\s+9|database/i.test(${found})`, { what: "the database's answer" });
  if (process.env.REQUIRE_DATABASE) assert.match(await page.eval(found), /Ada\s+2/);
});

test("the Tour's Music card has a piano whose keys play", { skip }, async () => {
  // PNO-9: a click on a key sends noteOn, which the card's handler shows
  // and plays; the Welcome card's link still goes there.
  const file = join(dir, "tour-music.html");
  writeFileSync(file, pageHtml);
  const page = await browser.open(pathToFileURL(file).href);
  await page.waitFor(`document.querySelector(".xt-top .xt-title")?.textContent === "Tour"`, { what: "the Tour to open", timeout: 10000 });
  await page.eval(`document.querySelector('.xt-top [data-link="Music"]').scrollIntoView({ block: "nearest" })`);
  await page.click(`.xt-top [data-link="Music"]`);
  await page.waitFor(`document.querySelectorAll('.xt-top .xt-piano path').length === 24`, { what: "the Music card's two octaves" });
  await new Promise((r) => setTimeout(r, 800));
  if (process.env.XT_SHOT) {
    const { data } = await page.send("Page.captureScreenshot", { format: "png" });
    writeFileSync(`${process.env.XT_SHOT}-tour-music.png`, Buffer.from(data, "base64"));
  }
  // E4, low on the white key.
  const [x, y] = await page.eval(`(() => { const r = document.querySelector('.xt-top .xt-piano path[data-key="64"]').getBoundingClientRect(); return [r.left + r.width / 2, r.bottom - 10]; })()`);
  await page.mouse("mousePressed", x, y);
  await page.mouse("mouseReleased", x, y);
  await page.waitFor(`(document.querySelector('.xt-top [data-name="Played"]')?.value ?? "") === "E4"`, { what: "noteOn for E4" });
});

test("the Tour's newest cards: lines with settings, a search field, a slider, instruments, and a shaped window", { skip }, async () => {
  const file = join(dir, "tour-newest.html");
  writeFileSync(file, pageHtml);
  const page = await browser.open(pathToFileURL(file).href);
  await page.waitFor(`document.querySelector(".xt-top .xt-title")?.textContent === "Tour"`, { what: "the Tour to open", timeout: 10000 });
  const goTo = async (card, part) => {
    // Back to the first card, whose links name the others.
    for (let i = 0; i < 30 && !(await page.eval(`!!document.querySelector('.xt-top [data-name="Intro"]')`)); i++) {
      const was = await page.eval(`[...document.querySelectorAll('.xt-top [data-name]')].map((d) => d.dataset.name).join()`);
      await page.click('.xt-top [data-name="Back"]');
      await page.waitFor(`[...document.querySelectorAll('.xt-top [data-name]')].map((d) => d.dataset.name).join() !== ${JSON.stringify(was)}`, { what: "the card before" });
      await new Promise((r) => setTimeout(r, 500));
    }
    await page.eval(`document.querySelector('.xt-top [data-link="${card}"]').scrollIntoView({ block: "nearest" })`);
    await page.click(`.xt-top [data-link="${card}"]`);
    await page.waitFor(`!!document.querySelector('.xt-top [data-name="${part}"]')`, { what: `the card ${card}` });
    await new Promise((r) => setTimeout(r, 800));
  };
  const shot = async (name) => {
    if (!process.env.XT_SHOT) return;
    await new Promise((r) => setTimeout(r, 300));
    const { data } = await page.send("Page.captureScreenshot", { format: "png" });
    writeFileSync(`${process.env.XT_SHOT}-tour-${name}.png`, Buffer.from(data, "base64"));
  };
  await shot("welcome");
  await goTo("Lists and lines", "Page");
  await page.click('.xt-top [data-name="Numbers"]');
  await page.click('.xt-top [data-name="Border"]');
  await page.waitFor(`document.querySelector('.xt-top [data-name="Page"]').innerHTML.includes("border")`, { what: "the lines' borders" });
  await shot("lines");
  await goTo("Choosing and finding", "Found");
  await page.click('.xt-top [data-name="Find a color"] .xt-search-icon');
  await page.press("tomato");
  await page.waitFor(`(document.querySelector('.xt-top [data-name="Chosen"]')?.value ?? "") === "Color: tomato"`, { what: "the color found as it is typed" });
  await shot("choosing");
  await page.key("Escape");
  await goTo("Music", "Instrument");
  await shot("instruments");
  // The instruments are in submenus, by family.
  await page.click('.xt-top [data-name="Instrument"]');
  await page.click({ selector: ".xt-menu-item", text: "Guitar" });
  await shot("instrument-menu");
  await page.click({ selector: ".xt-menu-item", text: "Jazz Guitar" });
  await page.waitFor(`document.querySelector('.xt-top [data-name="Instrument"]')?.textContent.includes("Jazz Guitar")`, { what: "the instrument chosen" });
  await page.click('.xt-top [data-name="Play instrument"]');
  await new Promise((r) => setTimeout(r, 500));
  await page.click('.xt-top [data-name="Stop tune"]');
  await goTo("Screen and paper", "Shaped window");
  await shot("screen");
  await page.click('.xt-top [data-name="Make a PDF"]');
  await page.waitFor(`(document.querySelector('.xt-top [data-name="Paper status"]')?.value ?? "") === "Saved as Tour card.pdf"`, { what: "the PDF file", timeout: 15000 });
  await page.click('.xt-top [data-name="Shaped window"]');
  await page.waitFor(`!!document.querySelector('[data-name="Pop"]')`, { what: "the shaped window" });
  await shot("balloon");
  await page.click('[data-name="Pop"]');
  await page.waitFor(`!document.querySelector('[data-name="Pop"]')`, { what: "the shaped window closed" });
  const errors = (await consoleLines(page)).filter((line) => /error/i.test(line));
  assert.deepEqual(errors, []);
});

test("the Tour's Effects and Gradients cards draw and answer clicks", { skip }, async () => {
  // The Welcome card's link goes to Effects, Back to Gradients; their
  // buttons add an effect, and change a gradient's type.
  const file = join(dir, "tour-cards.html");
  writeFileSync(file, pageHtml);
  const page = await browser.open(pathToFileURL(file).href);
  await page.waitFor(`document.querySelector(".xt-top .xt-title")?.textContent === "Tour"`, { what: "the Tour to open", timeout: 10000 });
  const shot = async (name) => {
    if (!process.env.XT_SHOT) return;
    const { data } = await page.send("Page.captureScreenshot", { format: "png" });
    writeFileSync(`${process.env.XT_SHOT}-${name}.png`, Buffer.from(data, "base64"));
  };
  const settle = () => new Promise((r) => setTimeout(r, 800));
  await page.click(`.xt-top [data-link="Effects"]`);
  await page.waitFor(`!!document.querySelector('[data-name="Drop shadow"]')`, { what: "the Effects card" });
  await settle();
  await page.click('[data-name="Drop shadow"]');
  await page.click('[data-name="Outer glow"]');
  await page.waitFor(`/color: 255,200,0/.test(document.querySelector('[data-name="Settings"]').value ?? document.querySelector('[data-name="Settings"]').textContent)`, { what: "the glow's settings" });
  await page.waitFor(`!!document.querySelector('#xt-effects filter')`, { what: "the effects drawn" });
  await shot("effects");
  await page.click('[data-name="Back"]');
  await page.waitFor(`document.querySelectorAll('.xt-ramp-stop').length === 3 && !!document.querySelector('.xt-gradient-from')`, { what: "the Gradients card, its stops and handles" });
  await settle();
  const fill = `document.querySelector('[data-name="Fill"]').style.backgroundImage`;
  const before = await page.eval(fill);
  await page.click('[data-name="radial"]');
  await page.waitFor(`${fill} !== ${JSON.stringify(before)}`, { what: "the gradient redrawn" });
  await shot("gradients");
});

test("the Color Swatches palette colors objects by a click and by a drag", { skip }, async () => {
  // SWL-4: a click sets the selected object's backColor; a swatch dragged
  // onto another object sets that one's.
  const page = await pageWith(`
set the topLeft of this stack to 560,160
create graphic "Box"
set the rect of graphic "Box" to 20,20,120,120
set the opaque of graphic "Box" to true
create button "Btn"
set the rect of button "Btn" to 160,20,260,60
open stack "swatches.xtstack.html"
palette stack "Color Swatches"
select graphic "Box" of card 1 of stack "Untitled"
put ready
`);
  await waitForMessage(page, "ready");
  await page.click('[aria-label="Close Message Box"]');
  // SWL-6: a swatch's tooltip names its color when the engine knows a name.
  assert.equal(await page.eval(`document.querySelector('[data-name="swatch 1"]').dataset.toolTip`), "black (0,0,0)");
  assert.equal(await page.eval(`document.querySelector('[data-name="swatch 2"]').dataset.toolTip`), "0,0,51");
  const box = (name) => page.eval(`(() => { const r = document.querySelector('[data-name="${name}"]').getBoundingClientRect(); return [r.left + r.width / 2, r.top + r.height / 2]; })()`);
  const bg = (name) => `getComputedStyle(document.querySelector('[data-name="${name}"]')).backgroundColor`;
  // A Web Safe swatch; the color it shows is the one it gives.
  const swatch = '[data-name="swatch 30"]';
  await page.waitFor(`!!document.querySelector('${swatch}')`, { what: "the swatches" });
  const color = await page.eval(`getComputedStyle(document.querySelector('${swatch}')).backgroundColor`);
  await page.click(swatch);
  await page.waitFor(`${bg("Box")} === ${JSON.stringify(color)}`, { what: "the selected graphic colored" });
  // Dragged onto the button.
  const [sx, sy] = await box("swatch 100");
  const [bx, by] = await box("Btn");
  const dragged = await page.eval(`getComputedStyle(document.querySelector('[data-name="swatch 100"]')).backgroundColor`);
  await page.mouse("mousePressed", sx, sy);
  await page.mouse("mouseMoved", sx + 10, sy + 10, { buttons: 1 });
  await page.mouse("mouseMoved", bx, by, { buttons: 1 });
  await page.mouse("mouseReleased", bx, by);
  await page.waitFor(`${bg("Btn")} === ${JSON.stringify(dragged)}`, { what: "the button colored by the drop" });
});

for (const tool of ["browse", "pointer"]) test(`a swatch dragged onto a card colors it, a gradient goes behind the controls, and a palette takes neither (${tool} tool)`, { skip }, async () => {
  // SWL-10, IDE-27.
  const page = await pageWith(`set the rect of this stack to "560,40,860,300"
set the name of this stack to "To"
create button "Btn"
set the rect of button "Btn" to 160,20,260,60
create stack "Bar"
set the rect of stack "Bar" to "560,350,760,440"
create button "Tell"
set the rect of button "Tell" to 10,10,90,34
set the script of button "Tell" to "on mouseUp; put the backColor of card 1 of stack " & quote & "To" & quote & " into c; put the number of graphics of card 1 of stack " & quote & "To" & quote & " into n; put empty into g; if n > 0 then put the layer of graphic 1 of card 1 of stack " & quote & "To" & quote & " && (the rect of graphic 1 of card 1 of stack " & quote & "To" & quote & " is the rect of card 1 of stack " & quote & "To" & quote & ") && the backGradient[" & quote & "type" & quote & "] of graphic 1 of card 1 of stack " & quote & "To" & quote & " into g; put " & quote & "[" & quote & " & c & " & quote & "] " & quote & " & n && g && (the backColor of this card is empty); end mouseUp"
palette stack "Bar"
open stack "swatches.xtstack.html"
palette stack "Color Swatches"
set the topLeft of stack "Color Swatches" to 20,20
hide message box
go stack "To"
choose ${tool} tool`);
  const middle = (name) => page.eval(`(() => { const r = document.querySelector('[data-name="${name}"]').getBoundingClientRect(); return [r.left + r.width / 2, r.top + r.height / 2]; })()`);
  const corner = (title) => page.eval(`(() => { const r = [...document.querySelectorAll(".xt-window")].find((w) => w.querySelector(".xt-title")?.textContent === "${title}").querySelector(".xt-card").getBoundingClientRect(); return [r.left, r.top]; })()`);
  await page.waitFor(`!!document.querySelector('[data-name="swatch 30"]')`, { what: "the swatches" });
  const drag = async (swatch, [x, y], escape = false) => {
    const [sx, sy] = await middle(swatch);
    await page.mouse("mousePressed", sx, sy);
    await page.mouse("mouseMoved", sx + 10, sy + 10, { buttons: 1 });
    await page.waitFor(`document.querySelector(".xt-drag-ghost")`, { what: "the drag" });
    for (const d of [2, 1, 0]) {
      await page.mouse("mouseMoved", x + d, y, { buttons: 1 });
      await new Promise((r) => setTimeout(r, 60));
    }
    if (escape) await page.send("Input.dispatchKeyEvent", { type: "keyDown", key: "Escape", code: "Escape", windowsVirtualKeyCode: 27 });
    await page.mouse("mouseReleased", x, y);
    await new Promise((r) => setTimeout(r, 300));
  };
  const rgb = async (swatch) => (await page.eval(`document.querySelector('[data-name="${swatch}"]').dataset.toolTip`)).match(/\d+,\d+,\d+/)[0];
  const tell = async (expected) => {
    await page.eval("xtUi.puts.length = 0");
    await page.click('[data-name="Tell"]');
    await waitForMessage(page, expected);
  };
  const [tx, ty] = await corner("To");
  const [bx, by] = await corner("Bar");
  const place = [tx + 60, ty + 150];
  const first = await rgb("swatch 30");
  await drag("swatch 30", [bx + 150, by + 60]);
  await drag("swatch 30", place, true);
  await tell("[] 0  true");
  await drag("swatch 30", place);
  await tell(`[${first}] 0  true`);
  await page.click({ selector: '[data-name="Kind"] [role=tab], [data-name="Kind"] button', text: "Gradients" });
  await page.waitFor(`!!document.querySelector('[data-name="gradient 2"]')`, { what: "the gradients" });
  await drag("gradient 2", place);
  await tell(`[${first}] 1 1 true linear true`);
  await drag("gradient 1", place);
  await tell(`[${first}] 1 1 true linear true`);
  if (process.env.XT_SHOT) {
    const { data } = await page.send("Page.captureScreenshot", { format: "png" });
    writeFileSync(`${process.env.XT_SHOT}-card-swatch.png`, Buffer.from(data, "base64"));
  }
  await page.click({ selector: '[data-name="Kind"] [role=tab], [data-name="Kind"] button', text: "Colors" });
  await page.waitFor(`!!document.querySelector('[data-name="swatch 100"]')`, { what: "the colors again" });
  const second = await rgb("swatch 100");
  await drag("swatch 100", place);
  // The button still gets a color of its own.
  await drag("swatch 30", await middle("Btn"));
  assert.equal(await page.eval(`getComputedStyle(document.querySelector('[data-name="Btn"]')).backgroundColor`), `rgb(${first.replaceAll(",", ", ")})`);
  await tell(`[${second}] 0  true`);
  // SWL-11: No Color takes the card's away again.
  await drag("swatch none", place);
  await tell("[] 0  true");
  const errors = (await consoleLines(page)).filter((line) => /error/i.test(line));
  assert.deepEqual(errors, []);
});

test("Draw Filled in the Tools palette fills the paint tools' shapes, as in HyperCard", { skip }, async () => {
  // TL-13: the FILLED swatch turns the global filled on and off, and shows
  // a square filled while it is on.
  const page = await pageWith(`set the topLeft of this stack to 560,160
open stack "tools.xtstack.html"
palette stack "Tools"
set the cClosed of stack "Tools" to "extras"
send "toolsLayout" to stack "Tools"
put ready
`);
  await waitForMessage(page, "ready");
  await page.click('[aria-label="Close Message Box"]');
  const square = '[data-name="sw filled pfilled"]';
  await page.waitFor(`document.querySelector('${square}')`, { what: "the FILLED swatch" });
  const dark = `(() => { const el = document.querySelector('${square}'); const p = el.querySelector("path, rect, ellipse, polygon") ?? el; return /rgb\\(40, 40, 40\\)/.test(getComputedStyle(p).fill + getComputedStyle(el).backgroundColor); })()`;
  const was = await page.eval(dark);
  await page.click(square);
  await page.waitFor(was ? `!${dark}` : dark, { what: "the square switched" });
  await page.click(square);
  await page.waitFor(was ? dark : `!${dark}`, { what: "and back" });
});

test("the Tools palette's widths and shapes are picked from menus", { skip }, async () => {
  // TL-6: a width swatch opens a menu of widths; a shape swatch opens a
  // grid of the shapes as a stack menu (MNU-28), and shows the one picked.
  const page = await pageWith(`set the topLeft of this stack to 560,160
open stack "tools.xtstack.html"
palette stack "Tools"
set the cClosed of stack "Tools" to "extras"
send "toolsLayout" to stack "Tools"
put ready
`);
  await waitForMessage(page, "ready");
  await page.click('[aria-label="Close Message Box"]');
  const text = (name) => page.eval(`document.querySelector('[data-name="${name}"]').value.trim()`);
  assert.match(await text("sw value gline"), /^\d+ ▾$/);
  await page.click('[data-name="sw value gline"]');
  await page.waitFor(`document.querySelector(".xt-menu-item")`, { what: "the widths" });
  await page.click({ selector: ".xt-menu-item", text: "8 px" });
  await page.waitFor(`document.querySelector('[data-name="sw value gline"]').value.trim() === "8 ▾"`, { what: "the width picked" });
  // TL-12: each width shows OXTide's LineSize icon, and Other... takes any
  // width, kept within the swatch's range.
  for (const key of ["gline", "gborder", "plsize"]) {
    assert.ok(await page.eval(`!!document.querySelector('[data-name="sw icon ${key}"]')`), `the ${key} icon`);
  }
  await page.click('[data-name="sw icon gborder"]');
  await page.waitFor(`document.querySelector(".xt-menu-item")`, { what: "the width menu" });
  // MNU-38: with no room for all of it on either side, the menu scrolls.
  await page.eval(`[...document.querySelectorAll(".xt-menu-item")].find((i) => i.textContent.includes("Other...")).scrollIntoView({ block: "center" })`);
  await page.click({ selector: ".xt-menu-item", text: "Other..." });
  await page.waitFor(`document.querySelector("dialog input")`, { what: "the ask dialog" });
  await page.eval(`(() => { const i = document.querySelector("dialog input"); i.value = "37"; })()`);
  await page.click({ selector: "dialog button", text: "OK" });
  await page.waitFor(`document.querySelector('[data-name="sw value gborder"]').value.trim() === "37 ▾"`, { what: "the width typed in" });
  if (process.env.XT_SHOT) {
    const { data } = await page.send("Page.captureScreenshot", { format: "png" });
    writeFileSync(process.env.XT_SHOT, Buffer.from(data, "base64"));
  }
  const menu = `document.querySelector(".xt-stack-menu")`;
  // The picture, wherever the page puts it: the element less its name.
  const picture = (sel) => `(document.querySelector('${sel}')?.outerHTML ?? "").replace(/data-(name|ref)="[^"]*"/g, "")`;
  const shape = picture('[data-name="sw shape brushshape"]');
  const before = await page.eval(shape);
  await page.click('[data-name="sw shape brushshape"]');
  await page.waitFor(`${menu}?.querySelectorAll('[data-name^="picture "]').length === 48`, { what: "the shapes: MetaCard's 36 and the 12 tonal brushes (PNT-29)" });
  const third = await page.eval(picture('.xt-stack-menu [data-name="picture 3"]'));
  await page.click('.xt-stack-menu [data-name="picture 3"]');
  await page.waitFor(`!${menu}`, { what: "the menu to close" });
  await page.waitFor(`${shape} !== ${JSON.stringify(before)}`, { what: "the swatch to show it" });
  assert.match(third, /data:image/);
  // The same shape; the swatch draws it in the window's ink (TL-23), the
  // white menu in black.
  const outline = (html) => atob(html.match(/data:image\/svg\+xml;base64,([^")]*)/)?.[1] ?? "").replace(/fill='[^']*'/, "");
  assert.equal(outline(await page.eval(shape)), outline(third));
});

test("the Tools palette's swatches line up with the tool buttons and center their pictures, at every width (TL-25)", { skip }, async () => {
  const keys = ["fill", "stroke", "gline", "gborder", "brush", "pen", "plsize", "pfilled", "brushshape", "sprayshape", "erasershape"];
  // Where each picture is, against its cell, in the page's pixels; a
  // width's picture is its icon and the text of its number together.
  const measure = `(() => {
    const box = (n) => { const el = document.querySelector('[data-name="' + n + '"]'); return el && getComputedStyle(el).display !== "none" ? el.getBoundingClientRect() : null; };
    const text = (n) => { const el = document.querySelector('[data-name="' + n + '"]'); const g = document.createElement("canvas").getContext("2d"); const cs = getComputedStyle(el); g.font = cs.fontWeight + " " + cs.fontSize + " " + cs.fontFamily; return g.measureText(el.value.trim()).width; };
    const out = {};
    for (const k of ${JSON.stringify(keys)}) {
      const cell = box("sw card " + k);
      let pic;
      if (box("sw icon " + k)) {
        const i = box("sw icon " + k), f = box("sw value " + k);
        pic = { left: i.left, right: f.left + text("sw value " + k), top: i.top, bottom: i.bottom };
      } else {
        const p = box("sw filled " + k) ?? box("sw shape " + k) ?? box("sw color " + k);
        pic = { left: p.left, right: p.right, top: p.top, bottom: p.bottom };
      }
      out[k] = { cx: (cell.left + cell.right) / 2, cy: cell.top + 13, px: (pic.left + pic.right) / 2, py: (pic.top + pic.bottom) / 2, left: cell.left };
    }
    out.tool = box("browse").left;
    return JSON.stringify(out);
  })()`;
  for (const cols of [1, 2, 3, 4, 5, 6, 8]) {
    // Each width in a page of its own: the palette reflows by its columns.
    const page = await pageWith(`set the topLeft of this stack to 560,160
open stack "tools.xtstack.html"
palette stack "Tools"
set the cClosed of stack "Tools" to "extras"
send "toolsSetCols ${cols}" to stack "Tools"
set the topLeft of stack "Tools" to 10,10
hide message box
put "cols ${cols}"
`);
    await waitForMessage(page, `cols ${cols}`);
    await page.waitFor(`!!document.querySelector('[data-name="sw card erasershape"]')`, { what: "the swatches" });
    const m = JSON.parse(await page.eval(measure));
    for (const k of keys) {
      const tol = ["gline", "gborder", "plsize"].includes(k) ? 2 : 1;
      assert.ok(Math.abs(m[k].px - m[k].cx) <= tol, `${cols} columns, ${k}: across ${m[k].px} vs ${m[k].cx}`);
      assert.ok(Math.abs(m[k].py - m[k].cy) <= 1, `${cols} columns, ${k}: down ${m[k].py} vs ${m[k].cy}`);
    }
    assert.ok(Math.abs(m.fill.left - m.tool) <= 1, `${cols} columns: the row starts at ${m.fill.left}, the tools at ${m.tool}`);
    assert.ok(Math.abs(m.brush.left - m.tool) <= 1, `${cols} columns: the paint row starts at ${m.brush.left}`);
  }
});

for (const look of ["light", "dark"]) test(`the BRUSH # menu has the tonal brushes in a row of their own, and one picked is the brush, in ${look} (PNT-29)`, { skip }, async () => {
  const page = await pageWith(`set the topLeft of this stack to 560,160
open stack "tools.xtstack.html"
set the stackAppearance of stack "Tools" to "${look}"
palette stack "Tools"
send "toolsRefreshSwatches" to stack "Tools"
set the cClosed of stack "Tools" to "extras"
send "toolsLayout" to stack "Tools"
put ready
`);
  await waitForMessage(page, "ready");
  await page.click('[aria-label="Close Message Box"]');
  const menu = `document.querySelector(".xt-stack-menu")`;
  await page.click('[data-name="sw shape brushshape"]');
  await page.waitFor(`${menu}?.querySelectorAll('[data-name^="picture "]').length === 48`, { what: "MetaCard's 36 and the tonal 12" });
  assert.equal(await page.eval(`${menu}.querySelector('[data-name="shape 210003"]').dataset.toolTip`), "bristle fan");
  if (process.env.XT_SHOT) {
    const { data } = await page.send("Page.captureScreenshot", { format: "png" });
    writeFileSync(`${process.env.XT_SHOT}-brush-menu-${look}.png`, Buffer.from(data, "base64"));
  }
  await page.click('.xt-stack-menu [data-name="picture 210003"]');
  await page.waitFor(`!${menu}`, { what: "the menu to close" });
  await page.waitFor(`atob(document.querySelector('[data-name="sw shape brushshape"]').src.split(",")[1]).includes("fill-opacity")`, { what: "the swatch to show the tonal brush" });
});

test("the Tour's Brushes card paints with a tonal brush clicked there, partly covering pixels (PNT-29)", { skip }, async () => {
  const file = join(dir, "tour-tonal.html");
  writeFileSync(file, pageHtml);
  const page = await browser.open(pathToFileURL(file).href);
  await page.waitFor(`document.querySelector(".xt-top .xt-title")?.textContent === "Tour"`, { what: "the Tour to open", timeout: 10000 });
  await page.click(`.xt-top [data-link="Brushes"]`);
  await page.waitFor(`document.querySelector('[data-name="tonal 210012"]')?.src?.startsWith("data:")`, { what: "the Brushes card" });
  assert.equal(await page.eval(`document.querySelector('[data-name="tonal 210002"]').dataset.toolTip`), "charcoal (210002)");
  await page.click('[data-name="tonal 210002"]');
  await new Promise((r) => setTimeout(r, 300));
  const r = JSON.parse(await page.eval(`JSON.stringify(document.querySelector('[data-name="Canvas"]').getBoundingClientRect())`));
  const [x, y] = [r.left + r.width * 0.2, r.top + r.height * 0.5];
  await page.send("Input.dispatchMouseEvent", { type: "mouseMoved", x, y, button: "none", buttons: 0 });
  await page.mouse("mousePressed", x, y);
  for (const dx of [10, 20, 30, 40, 50]) {
    await page.mouse("mouseMoved", x + dx, y, { buttons: 1 });
    await new Promise((res) => setTimeout(res, 120));
  }
  await page.mouse("mouseReleased", x + 50, y);
  await page.waitFor(`document.querySelector('[data-name="Canvas"]').src?.startsWith("data:")`, { what: "the stroke" });
  const { part } = JSON.parse(await page.eval(partlyClear("Canvas")));
  assert.ok(part > 20, `texture: ${part} partly covered pixels`);
  assert.equal(await page.eval(`getComputedStyle(document.querySelector('[data-name="Chosen"]')).display !== "none"`), true);
  if (process.env.XT_SHOT) {
    const { data } = await page.send("Page.captureScreenshot", { format: "png" });
    writeFileSync(`${process.env.XT_SHOT}-tour-brushes.png`, Buffer.from(data, "base64"));
  }
  // In dark, the swatches are drawn light (THM-4).
  await page.click({ selector: ".xt-menubar-item", text: "View" });
  await page.click({ selector: ".xt-menu-item", text: "Dark Appearance" });
  await page.waitFor(`atob(document.querySelector('[data-name="tonal 210001"]').src.split(",")[1]).includes("rgb(235,235,235)")`, { what: "the swatches in light ink" });
  if (process.env.XT_SHOT) {
    const { data } = await page.send("Page.captureScreenshot", { format: "png" });
    writeFileSync(`${process.env.XT_SHOT}-tour-brushes-dark.png`, Buffer.from(data, "base64"));
  }
});

test("the Color Swatches palette lists the engine's colors and the palettes folder", { skip }, async () => {
  // SWL-7: "libreXTalk Colors" and the folder's CSS2 Web Colors are in the
  // Lists menu; the bundle carries the folder.
  const page = await pageWith(`set the topLeft of this stack to 560,160
open stack "swatches.xtstack.html"
put ready
`);
  await waitForMessage(page, "ready");
  await page.click('[aria-label="Close Message Box"]');
  const pick = async (item) => {
    await page.click('[data-name="Lists"]');
    await page.waitFor(`document.querySelector(".xt-menu-item")`, { what: "the Lists menu" });
    await page.click({ selector: ".xt-menu-item", text: item });
  };
  const tip = (n) => `document.querySelector('[data-name="swatch ${n}"]')?.dataset.toolTip`;
  // After a short list the menu still shows every list (BTN-13's menuLines).
  await pick("Grays");
  await pick("CSS2 Web Colors");
  await page.waitFor(`${tip(17)} === "orange (255,165,0)"`, { what: "the CSS2 colors" });
  assert.equal(await page.eval(`document.querySelectorAll('[data-name^="swatch "]:not([data-name="swatch none"])').length`), 17);
  await pick("libreXTalk Colors");
  await page.waitFor(`document.querySelectorAll('[data-name^="swatch "]').length > 500`, { what: "the engine's colors" });
  assert.equal(await page.eval(tip(1)), "black (0,0,0)");
});

test("the Tour's Image tools card takes, turns, and recolors a picture, and steps a GIF", { skip }, async () => {
  const file = join(dir, "tour-images.html");
  writeFileSync(file, pageHtml);
  const page = await browser.open(pathToFileURL(file).href);
  await page.waitFor(`document.querySelector(".xt-top .xt-title")?.textContent === "Tour"`, { what: "the Tour to open", timeout: 10000 });
  await page.click(`.xt-top [data-link="Image tools"]`);
  await page.waitFor(`document.querySelector('[data-name="Ball"]')?.naturalWidth === 72`, { what: "the ball" });
  await new Promise((r) => setTimeout(r, 800));
  const src = (name) => page.eval(`document.querySelector('[data-name="${name}"]').src`);
  const press = async (button, changes) => {
    const before = await src(changes);
    await page.click(`.xt-top [data-name="${button}"]`);
    await page.waitFor(`(() => { const i = document.querySelector('[data-name="${changes}"]'); return i.complete && i.naturalWidth > 0 && i.src !== ${JSON.stringify(before)}; })()`, { what: `${button} to change ${changes}` });
  };
  for (const button of ["Snapshot", "Flip", "Rotate", "Recolor", "Recolor"]) await press(button, "Picture");
  for (const button of ["Step", "Step", "Play or stop", "Back and forth"]) await press(button, "Ball");
});

test("the Tour's Painting card keeps a stroke in its picture", { skip }, async () => {
  // PNT-16: a stroke that leaves the picture and comes back paints only in
  // it; no new image covers the card.
  const file = join(dir, "tour-paint.html");
  writeFileSync(file, pageHtml);
  const page = await browser.open(pathToFileURL(file).href);
  await page.waitFor(`document.querySelector(".xt-top .xt-title")?.textContent === "Tour"`, { what: "the Tour to open", timeout: 10000 });
  await page.click(`.xt-top [data-link="Painting"]`);
  await page.waitFor(`!!document.querySelector('[data-name="Canvas"]')`, { what: "the Painting card" });
  await new Promise((r) => setTimeout(r, 800));
  const images = `document.querySelectorAll(".xt-top .xt-image").length`;
  const before = await page.eval(images);
  const r = JSON.parse(await page.eval(`JSON.stringify(document.querySelector('[data-name="Canvas"]').getBoundingClientRect())`));
  const [x, y] = [r.left + r.width / 2, r.top + r.height / 2];
  await page.mouse("mousePressed", x, y);
  for (const [dx, dy] of [[20, 0], [r.width, 0], [r.width, 40], [30, 40], [10, 10]]) {
    await page.mouse("mouseMoved", x + dx, y + dy, { buttons: 1 });
    await new Promise((res) => setTimeout(res, 120));
  }
  await page.mouse("mouseReleased", x + 10, y + 10);
  await new Promise((res) => setTimeout(res, 800));
  assert.equal(await page.eval(images), before);
  // The next stroke starts on clear pixels, which let the press through to
  // the card (IMG-4): it still paints in the picture.
  const src = `document.querySelector('[data-name="Canvas"]').src`;
  const first = await page.eval(src);
  const [x2, y2] = [r.left + r.width * 0.15, r.top + r.height * 0.15];
  await page.send("Input.dispatchMouseEvent", { type: "mouseMoved", x: x2, y: y2, button: "none", buttons: 0 });
  await page.mouse("mousePressed", x2, y2);
  for (const dx of [10, 20, 30]) {
    await page.mouse("mouseMoved", x2 + dx, y2, { buttons: 1 });
    await new Promise((res) => setTimeout(res, 120));
  }
  await page.mouse("mouseReleased", x2 + 30, y2);
  await page.waitFor(`${src} !== ${JSON.stringify(first)}`, { what: "the second stroke" });
  assert.equal(await page.eval(images), before);
});

// The alphas of an image's picture, read in the page: whether any pixel is
// partly clear, which only a soft edge or a lighter stroke paints.
const partlyClear = (name) => `(async () => {
  const el = document.querySelector('[data-name="${name}"]');
  const img = new Image(); img.src = el.src; await img.decode();
  const c = document.createElement("canvas"); c.width = img.naturalWidth; c.height = img.naturalHeight;
  const g = c.getContext("2d"); g.drawImage(img, 0, 0);
  const d = g.getImageData(0, 0, c.width, c.height).data;
  let part = 0, whole = 0;
  for (let i = 3; i < d.length; i += 4) { if (d[i] === 255) whole++; else if (d[i] > 0) part++; }
  return JSON.stringify({ part, whole });
})()`;

test("Brush Settings sets the brush's hardness, spacing, and opacity with its sliders (TL-24)", { skip }, async () => {
  // TL-24: opened as a palette; the Tools palette tells it the shape; a
  // slider sets its setting as it moves, and the preview follows; in dark
  // its labels are light (THM-4).
  const page = await pageWith(`set the topLeft of this stack to 560,160
open stack "tools.xtstack.html"
palette stack "Tools"
set the cClosed of stack "Tools" to "extras"
send "toolsLayout" to stack "Tools"
xtShowBrushSettings
-- A round shape, which brushHardness softens; Tools tells the palette.
set the defaultStack to "Tools"
send "toolsNumSet brushshape, 7" to stack "Tools"
set the topLeft of stack "Brush Settings" to 640,140
hide message box
put "bs" && the mode of stack "Brush Settings"
`);
  await waitForMessage(page, "bs 4");
  await page.waitFor(`document.querySelector('[data-name="Shape number"]')?.value.includes("Brush 7")`, { what: "the palette told" });
  await page.waitFor(`document.querySelector('[data-name="Shape"]')?.src?.startsWith("data:")`, { what: "the shape from Tools" });
  const value = (name) => page.eval(`(() => { const el = document.querySelector('[data-name="${name} value"]'); return (el.value ?? el.textContent).trim(); })()`);
  assert.equal(await value("brushHardness"), "100");
  const preview = `atob(document.querySelector('[data-name="Preview"]').src.split(",")[1])`;
  assert.ok(!(await page.eval(`${preview}.includes("feGaussianBlur")`)), "hard: no softening");
  // All the way to the left: 0.
  await page.drag('[data-name="brushHardness"]', -200, 0);
  await page.waitFor(`(document.querySelector('[data-name="brushHardness value"]').value ?? "").trim() === "0"`, { what: "hardness 0" });
  await page.waitFor(`${preview}.includes("feGaussianBlur")`, { what: "the preview softened" });
  await page.drag('[data-name="brushOpacity"]', -200, 0);
  await page.waitFor(`(document.querySelector('[data-name="brushOpacity value"]').value ?? "").trim() === "0"`, { what: "opacity 0" });
  await page.waitFor(`${preview}.includes("opacity='0'")`, { what: "the preview see-through" });
  // To the end of the track, still inside the palette.
  await page.drag('[data-name="brushSpacing"]', 85, 0);
  await page.waitFor(`parseInt(document.querySelector('[data-name="brushSpacing value"]').value ?? "0") >= 190`, { what: "spacing near 200" });
  // PNT-30: a pattern swatch sets the brushPattern; None clears it.
  // The chosen swatch is drawn in the accent color.
  const chosen = (name) => `/43,\\s*95,\\s*217|2b5fd9/i.test(document.querySelector('[data-name="${name}"]').outerHTML)`;
  await page.waitFor(chosen("pattern none"), { what: "no pattern chosen at first" });
  await page.click('[data-name="pattern 22"]');
  await page.waitFor(chosen("pattern 22"), { what: "pattern 22 chosen" });
  await page.click('[data-name="pattern none"]');
  await page.waitFor(chosen("pattern none"), { what: "no pattern again" });
  if (process.env.XT_SHOT) {
    const { data } = await page.send("Page.captureScreenshot", { format: "png" });
    writeFileSync(`${process.env.XT_SHOT}-brush-settings-light.png`, Buffer.from(data, "base64"));
  }
  const ink = `getComputedStyle(document.querySelector('[data-name="brushHardness label"]')).color`;
  assert.equal(await page.eval(ink), "rgb(40, 40, 40)");
  const errors = (await consoleLines(page)).filter((line) => /error/i.test(line));
  assert.deepEqual(errors, []);
});

test("in dark, Brush Settings and the Tools palette's shapes and Draw Filled are drawn light (TL-23, TL-24)", { skip }, async () => {
  const page = await pageWith(`set the topLeft of this stack to 560,160
open stack "tools.xtstack.html"
set the stackAppearance of stack "Tools" to "dark"
palette stack "Tools"
send "toolsRefreshSwatches" to stack "Tools"
xtShowBrushSettings
set the stackAppearance of stack "Brush Settings" to "dark"
send "bsInk" to card 1 of stack "Brush Settings"
set the cClosed of stack "Tools" to "extras"
send "toolsLayout" to stack "Tools"
set the topLeft of stack "Brush Settings" to 640,140
hide message box
put "dark ready"
`);
  await waitForMessage(page, "dark ready");
  await page.waitFor(`document.querySelector('[data-name="sw shape brushshape"]')?.src`, { what: "the shape" });
  // TL-23: no swatch box under a shape or Draw Filled; a color keeps its.
  const shown = (name) => page.eval(`(() => { const el = document.querySelector('[data-name="${name}"]'); return !!el && getComputedStyle(el).display !== "none" && getComputedStyle(el).visibility !== "hidden" && getComputedStyle(el).opacity !== "0"; })()`);
  for (const key of ["brushshape", "sprayshape", "erasershape", "pfilled"]) {
    assert.equal(await shown(`sw color ${key}`), false, `no box on ${key}`);
  }
  assert.equal(await shown("sw color fill"), true, "FILL keeps its box");
  assert.ok((await page.eval(`atob(document.querySelector('[data-name="sw shape brushshape"]').src.split(",")[1])`)).includes("rgb(235,235,235)"), "the shape in the light ink");
  assert.equal(await page.eval(`getComputedStyle(document.querySelector('[data-name="brushHardness label"]')).color`), "rgb(235, 235, 235)");
  await page.waitFor(`atob(document.querySelector('[data-name="Shape"]').src.split(",")[1]).includes("rgb(235,235,235)")`, { what: "the palette's shape in the light ink" });
  if (process.env.XT_SHOT) {
    await new Promise((r) => setTimeout(r, 500));
    const { data } = await page.send("Page.captureScreenshot", { format: "png" });
    writeFileSync(`${process.env.XT_SHOT}-brush-settings-dark.png`, Buffer.from(data, "base64"));
  }
});

test("the Tour's Painting card opens Brush Settings, and hardness 0 paints a soft edge (TL-24, PNT-25)", { skip }, async () => {
  const file = join(dir, "tour-brush.html");
  writeFileSync(file, pageHtml);
  const page = await browser.open(pathToFileURL(file).href);
  await page.waitFor(`document.querySelector(".xt-top .xt-title")?.textContent === "Tour"`, { what: "the Tour to open", timeout: 10000 });
  await page.click(`.xt-top [data-link="Painting"]`);
  await page.waitFor(`!!document.querySelector('[data-name="Canvas"]')`, { what: "the Painting card" });
  await new Promise((r) => setTimeout(r, 800));
  await page.click('[data-name="Brush Settings"]');
  await page.waitFor(`!!document.querySelector('[data-name="brushHardness"]')`, { what: "the palette to open" });
  await page.drag('[data-name="brushHardness"]', -200, 0);
  await page.waitFor(`(document.querySelector('[data-name="brushHardness value"]').value ?? "").trim() === "0"`, { what: "hardness 0" });
  // A place in the picture the palette doesn't cover, with room for the stroke.
  const [x, y] = JSON.parse(await page.eval(`(() => {
    const el = document.querySelector('[data-name="Canvas"]'); const r = el.getBoundingClientRect();
    for (let fy = 0.2; fy < 0.9; fy += 0.1) for (let fx = 0.1; fx < 0.7; fx += 0.1) {
      const [x, y] = [r.left + r.width * fx, r.top + r.height * fy];
      const free = [0, 20, 40].every((dx) => { const at = document.elementFromPoint(x + dx, y); return at && (at === el || el.contains(at) || at.closest(".xt-top")); });
      if (free) return JSON.stringify([x, y]);
    }
    return "[0,0]";
  })()`));
  assert.ok(x > 0, "a place to paint");
  await page.send("Input.dispatchMouseEvent", { type: "mouseMoved", x, y, button: "none", buttons: 0 });
  await page.mouse("mousePressed", x, y);
  for (const dx of [10, 20, 30, 40]) {
    await page.mouse("mouseMoved", x + dx, y, { buttons: 1 });
    await new Promise((res) => setTimeout(res, 120));
  }
  await page.mouse("mouseReleased", x + 40, y);
  await page.waitFor(`document.querySelector('[data-name="Canvas"]').src?.match(/^(data|blob):/)`, { what: "the stroke" });
  if (process.env.XT_SHOT) {
    await new Promise((r) => setTimeout(r, 500));
    const { data } = await page.send("Page.captureScreenshot", { format: "png" });
    writeFileSync(`${process.env.XT_SHOT}-tour-brush.png`, Buffer.from(data, "base64"));
  }
  const { part } = JSON.parse(await page.eval(partlyClear("Canvas")));
  assert.ok(part > 0, `a soft edge: ${part} partly clear pixels`);
});

test("a click on an image's clear pixels goes to what is under it", { skip }, async () => {
  // IMG-4: the left half of the picture is clear, the right half drawn.
  const page = await pageWith(`set the topLeft of this stack to 560,160
create button "Under"
set the rect of button "Under" to 20,20,220,120
set the script of button "Under" to "on mouseUp; put button; end mouseUp"
create image "Over"
set the rect of image "Over" to 20,20,220,120
set the svgXML of image "Over" to "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 200 100'><rect x='100' y='0' width='100' height='100' fill='red'/></svg>"
set the script of image "Over" to "on mouseUp; put image; end mouseUp"
hide message box`);
  await page.waitFor(`document.querySelector('img[data-name="Over"]')?.complete`, { what: "the picture" });
  const r = JSON.parse(await page.eval(`JSON.stringify(document.querySelector('img[data-name="Over"]').getBoundingClientRect())`));
  const clickAt = async (x, y) => {
    // A move with no button down, as the mouse moves before a click.
    await page.send("Input.dispatchMouseEvent", { type: "mouseMoved", x, y, button: "none", buttons: 0 });
    await page.mouse("mousePressed", x, y);
    await page.mouse("mouseReleased", x, y);
  };
  await clickAt(r.left + r.width * 0.25, r.top + r.height / 2);
  await waitForMessage(page, "button");
  await clickAt(r.left + r.width * 0.75, r.top + r.height / 2);
  await waitForMessage(page, "image");
  // And back on the clear half, the button again.
  await clickAt(r.left + r.width * 0.2, r.top + r.height / 2);
  await page.waitFor(`(window.xtUi?.puts ?? []).filter((m) => m === "button").length === 2`, { what: "the button again" });
});

test("the Color Swatches palette has horizontal and vertical gradients, which run edge to edge on any object", { skip }, async () => {
  // SWL-14.
  const page = await pageWith(`set the topLeft of this stack to 560,160
create button "Btn"
set the rect of button "Btn" to 40,20,140,60
create graphic "Box"
set the rect of graphic "Box" to 40,80,240,140
create graphic "Slant"
set the rect of graphic "Slant" to 260,80,360,130
set the fillGradient["ramp"] of graphic "Slant" to "0,255,0,0,255" & return & "1,0,0,255,255"
set the fillGradient["from"] of graphic "Slant" to "260,80"
set the fillGradient["to"] of graphic "Slant" to "360,130"
put the long id of graphic "Slant" into tSlant
put the long id of button "Btn" into tBtn
put the long id of graphic "Box" into tBox
open stack "tools.xtstack.html"
palette stack "Tools"
open stack "swatches.xtstack.html"
palette stack "Color Swatches"
put "Color Swatches" into tPal
dispatch "swatchesShowKind" to stack tPal with "Gradients"
put the cGradient of graphic "gradient 15" of stack tPal into tAcross
put the cGradient of graphic "gradient 25" of stack tPal into tDown
dispatch "swatchesSetGradient" to stack tPal with tBtn, tAcross, false
dispatch "swatchesSetGradient" to stack tPal with tBox, tDown, false
put the tooltip of graphic "gradient 15" of stack tPal & slash & the tooltip of graphic "gradient 34" of stack tPal into tSaid
put slash & the backGradient["from"] of tBtn && the backGradient["to"] of tBtn after tSaid
put slash & the fillGradient["from"] of tBox && the fillGradient["to"] of tBox after tSaid
dispatch "toolsSwatchSet" to stack "Tools" with "gfill", tDown
put slash & the fillGradient["from"] of the templateGraphic && the fillGradient["to"] of the templateGraphic && the rect of the templateGraphic after tSaid
select tSlant
dispatch "swatchesAddGradient" to stack tPal
put slash & the cGradients of stack tPal after tSaid
put tSaid
`);
  await waitForMessage(page, "Gray horizontal/Copper vertical/40,40 140,40/140,80 140,140/50,0 50,100 0,0,100,100/Added|linear|0.00000,255,0,0,255;1.00000,0,0,255,255|0,0,1,1,0.5,0.88");
  if (process.env.XT_SHOT) {
    const { data } = await page.send("Page.captureScreenshot", { format: "png" });
    writeFileSync(`${process.env.XT_SHOT}-runs.png`, Buffer.from(data, "base64"));
  }
});

test("the Gradients tab fades the Tools palette's fill color to none, over a checkerboard", { skip }, async () => {
  // SWL-15.
  const page = await pageWith(`set the rect of this stack to 560,160,900,400
set the backColor of this card to "255,120,0"
create graphic "Box"
set the rect of graphic "Box" to 20,20,220,120
set the lineSize of graphic "Box" to 0
open stack "tools.xtstack.html"
palette stack "Tools"
set the topLeft of stack "Tools" to 10,440
open stack "swatches.xtstack.html"
palette stack "Color Swatches"
set the topLeft of stack "Color Swatches" to 40,60
dispatch "swatchesShowKind" to stack "Color Swatches" with "Gradients"
put the cGradient of graphic "current horizontal" of stack "Color Swatches" into tSaid
dispatch "toolsSwatchSet" to stack "Tools" with "fill", "#0080FF"
put return & the cGradient of graphic "current vertical" of stack "Color Swatches" after tSaid
put return & (there is an image "checks gradient 2" of stack "Color Swatches") && (there is an image "checks gradient 1" of stack "Color Swatches") after tSaid
hide message box
choose pointer tool
select graphic "Box" of card 1 of stack "Untitled"
put tSaid`);
  await waitForMessage(page, "Current color to none, horizontal|linear|0,0,0,0,255;1,0,0,0,0|0,0.5,1,0.5,0,1\nCurrent color to none, vertical|linear|0,0,128,255,255;1,0,128,255,0|0.5,0,0.5,1,1,0\ntrue false");
  await page.click('[data-name="current vertical"]');
  await page.waitFor(`/url\\(/.test(document.querySelector('[data-name="Box"]').style.backgroundImage + document.querySelector('[data-name="Box"]').innerHTML)`, { what: "the box filled" });
  const { data } = await page.send("Page.captureScreenshot", { format: "png" });
  if (process.env.XT_SHOT) writeFileSync(`${process.env.XT_SHOT}-fades.png`, Buffer.from(data, "base64"));
  const at = (dy) => page.eval(`(async () => {
    const r = document.querySelector('[data-name="Box"]').getBoundingClientRect();
    const img = new Image(); img.src = "data:image/png;base64,${data}"; await img.decode();
    const c = document.createElement("canvas"); c.width = img.width; c.height = img.height;
    const g = c.getContext("2d"); g.drawImage(img, 0, 0);
    return [...g.getImageData(Math.round(r.left + r.width / 2), Math.round(r.top + r.height * ${dy}), 1, 1).data].slice(0, 3);
  })()`);
  const near = (got, want) => assert.ok(got.every((v, i) => Math.abs(v - want[i]) <= 12), `${got} isn't near ${want}`);
  near(await at(0.03), [0, 128, 255]);
  near(await at(0.97), [255, 120, 0]);
});

test("the Color Swatches palette reads GIMP gradient files from the palettes folder", { skip }, async () => {
  // SWL-8: the folder's librextalk-dawn.ggr is a tile after the built-in
  // gradients; each segment gives stops at its ends and its middle.
  const page = await pageWith(`set the topLeft of this stack to 560,160
open stack "swatches.xtstack.html"
dispatch "swatchesShowKind" to stack "Color Swatches" with "Gradients"
put the cGradient of graphic "gradient 35" of stack "Color Swatches"
`);
  await waitForMessage(page, "Dawn|linear|0,26,26,77,255;0.4,128,64,77,255;0.6,230,102,77,255;0.8,243,166,115,255;1,255,230,153,255");
  assert.equal(await page.eval(`document.querySelector('[data-name="gradient 35"]')?.dataset.toolTip`), "Dawn");
});

test("a part gone from under the mouse is left before the next is entered", { skip }, async () => {
  // EVT-19: the browser doesn't say that a part taken away was left, so its
  // mouseLeave is the page's to send, and first: the Tools palette lights
  // a tool on mouseEnter and puts it out on mouseLeave.
  const page = await pageWith(`create field "Log"
set the rect of field "Log" to 20,100,300,200
create button "Under"
set the rect of button "Under" to 20,20,120,60
create graphic "Over"
set the opaque of graphic "Over" to true
set the rect of graphic "Over" to 20,20,120,60
set the script of graphic "Over" to "on mouseEnter" & return & "put 1 & comma after field 1" & return & "hide me" & return & "end mouseEnter" & return & "on mouseLeave" & return & "put 2 & comma after field 1" & return & "end mouseLeave"
set the script of button "Under" to "on mouseEnter" & return & "put 3 & comma after field 1" & return & "end mouseEnter"
put ready
`);
  await waitForMessage(page, "ready");
  await page.click('[aria-label="Close Message Box"]');
  const r = JSON.parse(await page.eval(`JSON.stringify(document.querySelector('.xt-top [data-name="Over"]').getBoundingClientRect())`));
  const move = (dx) => page.send("Input.dispatchMouseEvent", { type: "mouseMoved", x: r.x + dx, y: r.y + 20, button: "none", buttons: 0 });
  await move(30);
  await page.waitFor(`!document.querySelector('.xt-top [data-name="Over"]')?.offsetWidth`, { what: "it to hide" });
  await move(31);
  const log = `document.querySelector('.xt-top [data-name="Log"]').value ?? document.querySelector('.xt-top [data-name="Log"]').textContent`;
  await page.waitFor(`(${log}).length >= 6`, { what: "all three messages" });
  assert.equal(await page.eval(log), "1,2,3,");
});

test("a press picks a tool in the Tools palette, and Edit lights with it", { skip }, async () => {
  // TL-7: the press chooses, though the release slides off the icon onto
  // the label; the Pointer (Edit) tool lights with any tool but Browse,
  // also when a script chooses; the SVG Icon tool makes one.
  const page = await pageWith(`set the topLeft of this stack to 720,160
create button "Go"
set the rect of button "Go" to 20,20,120,50
set the script of button "Go" to "on mouseUp" & return & "choose button tool" & return & "end mouseUp"
open stack "tools.xtstack.html"
palette stack "Tools"
put ready
`);
  await waitForMessage(page, "ready");
  await page.click('[aria-label="Close Message Box"]');
  const win = `[...document.querySelectorAll(".xt-window")].find((w) => w.querySelector(".xt-title")?.textContent === "Tools")`;
  const lit = `[...(${win}).querySelectorAll(".xt-button")].filter((e) => !["rgba(0, 0, 0, 0)", "transparent"].includes(getComputedStyle(e).backgroundColor)).map((e) => e.dataset.name).join()`;
  const slide = async (name) => {
    const r = JSON.parse(await page.eval(`JSON.stringify((${win}).querySelector('.xt-button[data-name="${name}"]').getBoundingClientRect())`));
    const y = r.y + r.height / 2;
    await page.send("Input.dispatchMouseEvent", { type: "mouseMoved", x: r.x + 20, y, button: "none", buttons: 0 });
    await page.mouse("mousePressed", r.x + 20, y);
    await page.mouse("mouseMoved", r.x + 40, y);
    await page.mouse("mouseReleased", r.x + 40, y);
  };
  const shows = (names) => page.waitFor(`${lit} === "${names}"`, { what: `${names} lit` });
  await slide("field");
  await shows("pointer,field");
  await slide("checkbox");
  await shows("pointer,checkbox");
  await slide("browse");
  await shows("browse");
  await page.click('.xt-top [data-name="Go"]');
  await shows("pointer,button");
  await slide("svgicon");
  // The pointer is still over the SVG Icon's button, which shows that too.
  // A hand is never quite still: on a slow machine the redraw may have put
  // a new button under the pointer, which hears of it when it moves.
  await page.waitFor(`!!document.querySelector(".xt-top .xt-card .xt-graphic")`, { what: "the new SVG icon" });
  const over = JSON.parse(await page.eval(`JSON.stringify((${win}).querySelector('.xt-button[data-name="svgicon"]').getBoundingClientRect())`));
  await page.send("Input.dispatchMouseEvent", { type: "mouseMoved", x: over.x + 42, y: over.y + over.height / 2, button: "none", buttons: 0 });
  await shows("pointer,svgicon");
});

test("a double-click on a tool places a part on the card, never in the palette", { skip }, async () => {
  // TL-4: with a real mouse, on each kind of tool, whether the pointer is on
  // its icon or its label; a single click still only chooses, to draw with.
  const page = await pageWith(`set the topLeft of this stack to 560,160
open stack "tools.xtstack.html"
palette stack "Tools"
put ready
`);
  await waitForMessage(page, "ready");
  await page.click('[aria-label="Close Message Box"]');
  const win = `[...document.querySelectorAll(".xt-window")].find((w) => w.querySelector(".xt-title")?.textContent === "Tools")`;
  const count = `document.querySelectorAll(".xt-top .xt-card > [data-ref]").length`;
  const inPalette = `(${win}).querySelectorAll(".xt-card > [data-ref]").length`;
  const before = await page.eval(inPalette);
  const press = async (name, dx, clickCount) => {
    const r = JSON.parse(await page.eval(`JSON.stringify((${win}).querySelector('.xt-button[data-name="${name}"]').getBoundingClientRect())`));
    const at = { x: r.x + dx, y: r.y + r.height / 2, button: "left", clickCount };
    if (clickCount === 1) await page.send("Input.dispatchMouseEvent", { ...at, type: "mouseMoved", button: "none", buttons: 0 });
    await page.send("Input.dispatchMouseEvent", { ...at, type: "mousePressed", buttons: 1 });
    await page.send("Input.dispatchMouseEvent", { ...at, type: "mouseReleased", buttons: 0 });
  };
  let made = 0;
  // Rectangle and Curve are just below the swatches, whose groups' empty
  // space covered them (GRP-3); on Oval the mouse moves from the icon to the
  // label; the SVG Icon tool makes one on the first press, and only one.
  const tries = [["field", 12, 12], ["button", 40, 40], ["oval", 20, 32], ["rectangle", 40, 40], ["curve", 12, 12], ["image", 12, 12], ["svgicon", 12, 12], ["slider", 12, 12]];
  for (const [name, dx, then] of tries) {
    await press(name, dx, 1);
    await press(name, then, 2);
    made++;
    await page.waitFor(`${count} === ${made}`, { what: `a ${name} on the card, the ${made}th part` });
  }
  assert.equal(await page.eval(inPalette), before, "nothing new in the palette");
});

test("the tool under the mouse can be read, in light and in dark (TL-29)", { skip }, async () => {
  for (const look of ["light", "dark"]) {
    const page = await pageWith(`open stack "tools.xtstack.html"
set the stackAppearance of stack "Tools" to "${look}"
palette stack "Tools"
put ready
`);
    await waitForMessage(page, "ready");
    const tool = `document.querySelector('.xt-button[data-name="field"]')`;
    const r = JSON.parse(await page.eval(`JSON.stringify(${tool}.getBoundingClientRect())`));
    await page.send("Input.dispatchMouseEvent", { type: "mouseMoved", x: r.x + 60, y: r.y + r.height / 2, button: "none", buttons: 0 });
    await page.waitFor(`!["rgba(0, 0, 0, 0)", "transparent"].includes(getComputedStyle(${tool}).backgroundColor)`, { what: `the ${look} highlight` });
    const [back, label] = JSON.parse(await page.eval(`JSON.stringify([getComputedStyle(${tool}).backgroundColor, getComputedStyle(${tool}).color])`))
      .map((color) => color.match(/[\d.]+/g).slice(0, 3).map(Number).reduce((a, b) => a + b) / 3);
    assert.ok(Math.abs(back - label) > 120, `${look}: ${back} behind ${label}`);
  }
});

test("the Tools palette's Data Grid puts a table on the card, ready to move, size, and use", { skip }, async () => {
  // DGR-17: one press makes one grid, a second soon after no other. It is
  // selected whole, so a drag on a cell moves it and the corner sizes it;
  // with the browse tool a click chooses a line.
  const page = await pageWith(`set the topLeft of this stack to 560,160
set the script of this stack to "on selectionChanged; put" && quote & "line" & quote && "&& the dgHilitedLine of the target; end selectionChanged"
open stack "tools.xtstack.html"
palette stack "Tools"
put ready
`);
  await waitForMessage(page, "ready");
  await page.click('[aria-label="Close Message Box"]');
  const press = async (name, clickCount) => {
    const win = `[...document.querySelectorAll(".xt-window")].find((w) => w.querySelector(".xt-title")?.textContent === "Tools")`;
    const r = JSON.parse(await page.eval(`JSON.stringify((${win}).querySelector('.xt-button[data-name="${name}"]').getBoundingClientRect())`));
    const at = { x: r.x + 40, y: r.y + r.height / 2, button: "left", clickCount };
    await page.send("Input.dispatchMouseEvent", { ...at, type: "mouseMoved", button: "none", buttons: 0 });
    await page.send("Input.dispatchMouseEvent", { ...at, type: "mousePressed", buttons: 1 });
    await page.send("Input.dispatchMouseEvent", { ...at, type: "mouseReleased", buttons: 0 });
  };
  await press("datagrid", 1);
  const all = ["Column 1", "Column 2", "Column 3", "Item 1", "Item 2", "Item 3"];
  const shown = `[...document.querySelectorAll(".xt-top .xt-field, .xt-top textarea")].map((f) => f.value ?? f.textContent)`;
  await page.waitFor(`${JSON.stringify(all)}.every((t) => ${shown}.includes(t))`, { what: "the columns and lines" });
  await press("datagrid", 2);
  const grids = `document.querySelectorAll(".xt-top .xt-card > .xt-group").length`;
  assert.equal(await page.eval(grids), 1);
  const rect = async () => JSON.parse(await page.eval(`(() => { const r = document.querySelector(".xt-top .xt-card > .xt-group").getBoundingClientRect(); return JSON.stringify([r.x, r.y, r.width, r.height].map(Math.round)); })()`));
  const drag = async (x, y, dx, dy) => {
    await page.send("Input.dispatchMouseEvent", { type: "mouseMoved", x, y, button: "none", buttons: 0 });
    await page.mouse("mousePressed", x, y);
    await page.mouse("mouseMoved", x + dx / 2, y + dy / 2);
    await page.mouse("mouseMoved", x + dx, y + dy);
    await page.mouse("mouseReleased", x + dx, y + dy);
  };
  const [x, y, width, height] = await rect();
  assert.deepEqual([width, height], [315, 140]);
  // On its third column, as the palette covers the first.
  await drag(x + 250, y + 30, 20, 30);
  // Within a few pixels, as a drag may snap to what it passes.
  const moved = (w, h) => `(() => { const r = document.querySelector(".xt-top .xt-card > .xt-group").getBoundingClientRect(); return [r.x - ${x + 20}, r.y - ${y + 30}, r.width - ${w}, r.height - ${h}].every((by) => Math.abs(by) < 6); })()`;
  await page.waitFor(moved(315, 140), { what: "the grid moved" });
  await drag(x + 20 + 315, y + 30 + 140, -40, -20);
  await page.waitFor(moved(275, 120), { what: "the grid sized" });
  await press("browse", 1);
  const item = `[...document.querySelectorAll('.xt-top [data-name="dgList"] [data-name="Column 1"]')].find((f) => f.value === "Item 2")`;
  const at = JSON.parse(await page.eval(`JSON.stringify(${item}.getBoundingClientRect())`));
  await page.send("Input.dispatchMouseEvent", { type: "mouseMoved", x: x + 240, y: at.y + 8, button: "none", buttons: 0 });
  await page.mouse("mousePressed", x + 240, at.y + 8);
  await page.mouse("mouseReleased", x + 240, at.y + 8);
  await waitForMessage(page, "line 2");
});

test("the Tools palette's Grid Form makes a form whose row can be redesigned (DGR-18)", { skip }, async () => {
  // Its row template is in a substack; the objects' menu shows it, and
  // makes the rows anew from it.
  const page = await pageWith(`set the topLeft of this stack to 560,160
open stack "tools.xtstack.html"
palette stack "Tools"
put ready
`);
  await waitForMessage(page, "ready");
  await page.click('[aria-label="Close Message Box"]');
  await page.click('.xt-button[data-name="gridform"]');
  const rows = `[...document.querySelectorAll('.xt-card [data-name="dgList"] [data-name="Label"]')].map((e) => e.value ?? e.textContent).join()`;
  await page.waitFor(`${rows} === "Item 1,Item 2,Item 3"`, { what: "the three rows" });
  const menu = async (item) => {
    const at = await page.eval(`(() => { const r = document.querySelector('[data-name="dgList"]').getBoundingClientRect(); return [r.right - 30, r.top + 10]; })()`);
    for (const type of ["mousePressed", "mouseReleased"]) await page.send("Input.dispatchMouseEvent", { type, x: at[0], y: at[1], button: "right", clickCount: 1 });
    await page.click({ selector: ".xt-menu-item", text: item });
  };
  const gap = `(() => { const y = [...document.querySelectorAll('[data-name="dgList"] [data-name="Background"]')].map((e) => e.getBoundingClientRect().top).sort((a, b) => a - b); return Math.round(y[1] - y[0]); })()`;
  assert.equal(await page.eval(gap), 32);
  await menu("Edit Row Template");
  await page.waitFor(`document.querySelector(".xt-top .xt-title")?.textContent === "Row Templates"`, { what: "the template's window" });
  await page.waitFor(`!!document.querySelector(".xt-top .xt-selected")`, { what: "the template selected" });
});

test("the Inspector sets a data grid and its columns up (DGR-19)", { skip }, async () => {
  const page = await pageWith(`create dataGrid "T"
put the long id of it into g
set the rect of g to 20,20,300,160
set the dgProp["style"] of g to "table"
set the dgText[true] of g to "Name" & tab & "Price" & return & "Cherry" & tab & "3"
hide message box
choose pointer tool
select group "T"
xtShowInspector
set the rect of stack "Inspector" to 420,40,720,470
put ready
`);
  await waitForMessage(page, "ready");
  const win = `[...document.querySelectorAll(".xt-window")].find((w) => w.querySelector(".xt-title")?.textContent.startsWith("Inspector"))`;
  // The control beside a row's name.
  const beside = (name) => `(() => { const all = [...(${win}).querySelectorAll('[data-name^="n"]')]; const n = all.find((e) => /^n\\d+$/.test(e.dataset.name) && (e.value ?? e.textContent).trim() === "${name}"); return n && (${win}).querySelector('[data-name="v' + n.dataset.name.slice(1) + '"]'); })()`;
  await page.waitFor(`!!${beside("show header")}`, { what: "the grid's rows" });
  const click = async (name) => {
    const [x, y] = await page.eval(`(() => { const e = ${beside(name)}; e.scrollIntoView({ block: "center" }); const r = e.getBoundingClientRect(); return [r.x + 10, r.y + r.height / 2]; })()`);
    for (const type of ["mouseMoved", "mousePressed", "mouseReleased"]) await page.send("Input.dispatchMouseEvent", { type, x, y, button: type === "mouseMoved" ? "none" : "left", clickCount: type === "mouseMoved" ? 0 : 1 });
  };
  const header = `[...document.querySelectorAll('[data-name="xtHeader"]')].some((e) => e.offsetParent)`;
  assert.equal(await page.eval(header), true);
  await click("show header");
  await page.waitFor(`!(${header})`, { what: "the header gone" });
});

test("an image turned by its angle is drawn turned, and clear beside its picture", { skip }, async () => {
  // IMG-19: 80 by 40, its left half painted, turned a quarter counter-
  // clockwise: its left end is at the bottom. A press on the clear part
  // goes to the button under it (IMG-4).
  const page = await pageWith(`create button "Under"
set the rect of button "Under" to 20,20,260,200
set the script of button "Under" to "on mouseUp" & return & "put under" & return & "end mouseUp"
create image "A"
set the rect of image "A" to 0,0,40,20
put empty into tAlpha
repeat 20
  repeat with x = 1 to 40
    if x <= 20 then put numToByte(255) after tAlpha else put numToByte(0) after tAlpha
  end repeat
end repeat
set the alphaData of image "A" to tAlpha
set the rect of image "A" to 50,50,130,90
set the script of image "A" to "on mouseUp" & return & "put picture" & return & "end mouseUp"
set the angle of image "A" to 90
put ready`);
  await waitForMessage(page, "ready");
  const shown = `(() => { const c = document.querySelector(".xt-top .xt-card").getBoundingClientRect(); const r = document.querySelector(".xt-top img.xt-image").getBoundingClientRect(); return [r.x - c.x, r.y - c.y, r.width, r.height].map(Math.round).join(); })()`;
  await page.waitFor(`${shown} === "70,30,40,80"`, { what: "the turned image's place" });
  await page.waitFor(`document.querySelector(".xt-top img.xt-image").complete`, { what: "the picture" });
  const card = JSON.parse(await page.eval(`JSON.stringify(document.querySelector(".xt-top .xt-card").getBoundingClientRect())`));
  const click = async (x, y) => {
    for (const type of ["mouseMoved", "mousePressed", "mouseReleased"]) {
      await page.send("Input.dispatchMouseEvent", { type, x: card.x + x, y: card.y + y, button: type === "mouseMoved" ? "none" : "left", buttons: type === "mousePressed" ? 1 : 0, clickCount: 1 });
    }
  };
  await click(90, 95);
  await waitForMessage(page, "picture");
  await click(90, 45);
  await waitForMessage(page, "under");
});

test("painting where there is no image makes one that fits the paint", { skip }, async () => {
  // PNT-17: nothing is made while the mouse is down; the release makes an
  // image around the stroke; the next stroke there paints in it, and one
  // begun on the first image stays in that.
  const page = await pageWith(`create image "One"
set the rect of image "One" to 20,20,80,80
choose brush tool`);
  await page.click('[aria-label="Close Message Box"]').catch(() => {});
  await page.waitFor(`!!document.querySelector(".xt-top .xt-creating")`, { what: "painting mode" });
  // PNT-23: the pointer is the brush itself.
  assert.match(await page.eval(`getComputedStyle(document.querySelector(".xt-top .xt-card")).cursor`), /^url\(.*\) 15 15, auto$/);
  const card = JSON.parse(await page.eval(`JSON.stringify(document.querySelector(".xt-top .xt-card").getBoundingClientRect())`));
  const images = () => page.eval(`[...document.querySelectorAll(".xt-top .xt-card .xt-image")].map((i) => [i.offsetLeft, i.offsetTop, i.offsetWidth, i.offsetHeight].join())`);
  const stroke = async (x1, y1, x2, y2, held) => {
    const at = (x, y) => [card.x + x, card.y + y];
    await page.mouse("mousePressed", ...at(x1, y1));
    for (let i = 1; i <= 4; i++) await page.mouse("mouseMoved", ...at(x1 + ((x2 - x1) * i) / 4, y1 + ((y2 - y1) * i) / 4), { buttons: 1 });
    await held?.();
    await page.mouse("mouseReleased", ...at(x2, y2));
  };
  await stroke(150, 100, 190, 100, async () => {
    await page.waitFor(`!!document.querySelector(".xt-top .xt-paint-live")`, { what: "the paint while the mouse is down" });
    assert.equal((await images()).length, 1);
  });
  await page.waitFor(`document.querySelectorAll(".xt-top .xt-card .xt-image").length === 2`, { what: "the new image" });
  const two = await images();
  // The brush covers 7 pixels: 47 by 7, and 4 more on each side.
  assert.equal(two[1].split(",").slice(2).join(), "55,15");
  const src = (n) => page.eval(`document.querySelectorAll(".xt-top .xt-card .xt-image")[${n}].src ?? ""`);
  for (const [n, path] of [[0, [50, 50, 150, 100]], [1, [148, 98, 148, 103]]]) {
    const before = await src(n);
    await stroke(...path);
    await page.waitFor(`(document.querySelectorAll(".xt-top .xt-card .xt-image")[${n}].src ?? "") !== ${JSON.stringify(before)}`, { what: `paint in image ${n + 1}` });
    assert.deepEqual(await images(), two);
  }
});

test("Option-dragging an image's handle adds room to paint, without scaling", { skip }, async () => {
  // EDM-14: while the mouse is down only the outline follows it; the
  // release gives the image its new size, and its picture has that size.
  const page = await pageWith(`set the grid to false
create image "One"
set the rect of image "One" to 40,40,80,70
repeat 1200 times
  put numToByte(0) & numToByte(255) & numToByte(0) & numToByte(0) after tData
end repeat
set the imageData of image "One" to tData
choose pointer tool
select image "One"`);
  await page.waitFor(`document.querySelectorAll(".xt-handle").length === 8`, { what: "the handles" });
  const size = (what) => page.eval(`(() => { const e = document.querySelector("${what}"); return [e.offsetWidth, e.offsetHeight].join(); })()`);
  const image = ".xt-top .xt-card .xt-image";
  const before = await size(".xt-selected");
  const { x, y } = await page.center(".xt-handle-se");
  const alt = { modifiers: 1 };
  await page.mouse("mousePressed", x, y, alt);
  await page.mouse("mouseMoved", x + 15, y + 10, { ...alt, buttons: 1 });
  await page.mouse("mouseMoved", x + 30, y + 20, { ...alt, buttons: 1 });
  await page.waitFor(`document.querySelector(".xt-selected").offsetWidth === ${Number(before.split(",")[0]) + 30}`, { what: "the outline" });
  assert.equal(await size(image), "40,30");
  await page.mouse("mouseReleased", x + 30, y + 20, alt);
  await page.waitFor(`document.querySelector("${image}").offsetWidth === 70`, { what: "the larger image" });
  assert.equal(await size(image), "70,50");
  await page.waitFor(`document.querySelector("${image}").naturalWidth === 70`, { what: "its picture, as large" });
});

test("the Color Swatches palette recolors a selected image", { skip }, async () => {
  // SWL-9, IMG-14: black, the first of Web Safe, takes the place of the
  // picture's first color.
  const page = await pageWith(`set the topLeft of this stack to 560,160
create image "Pic"
set the rect of image "Pic" to 20,20,60,60
repeat 1600 times
  put numToByte(0) & numToByte(255) & numToByte(0) & numToByte(0) after tData
end repeat
set the imageData of image "Pic" to tData
choose pointer tool
open stack "swatches.xtstack.html"
palette stack "Color Swatches"
select image "Pic" of card 1 of stack "Untitled"
put ready
`);
  await waitForMessage(page, "ready");
  await page.click('[aria-label="Close Message Box"]');
  const src = `document.querySelector('[data-name="Pic"]').src`;
  const red = await page.eval(src);
  const recolor = async () => {
    await page.click('[data-name="Lists"]');
    await page.waitFor(`!!document.querySelector(".xt-menu-item")`, { what: "the lists" });
    await page.click({ selector: ".xt-menu-item", text: "Recolor the Selected Image" });
  };
  await recolor();
  await page.waitFor(`${src} !== ${JSON.stringify(red)}`, { what: "the image recolored" });
  const pixel = await page.eval(`(async () => {
    const img = document.querySelector('[data-name="Pic"]');
    await img.decode();
    const c = Object.assign(document.createElement("canvas"), { width: 1, height: 1 }).getContext("2d");
    c.drawImage(img, 0, 0);
    return [...c.getImageData(0, 0, 1, 1).data].join();
  })()`);
  assert.equal(pixel, "0,0,0,255");
});

test("snapshots of a button, a hidden group, part of a card, and another card", { skip }, async () => {
  // SNP-1, SNP-2: each is read back by its pixels. A rect is the card's,
  // and only what it shares with the object is drawn.
  const page = await pageWith(`function at pImage, pX, pY
  local n
  put (pY * the width of pImage + pX) * 4 into n
  put the imageData of pImage into tData
  put the alphaData of pImage into tAlpha
  return byteToNum(byte n + 2 of tData) & "," & byteToNum(byte n + 3 of tData) & "," & byteToNum(byte n + 4 of tData) & "," & byteToNum(byte n div 4 + 1 of tAlpha)
end at
on report pImage, pX, pY
  put the width of pImage & "x" & the height of pImage && at(pImage, pX, pY) & return after field "Out"
end report
create field "Out"
set the rect of field "Out" to 10,200,390,390
create graphic "Red"
set the style of graphic "Red" to "rectangle"
set the opaque of graphic "Red" to true
set the backColor of graphic "Red" to "255,0,0"
set the rect of graphic "Red" to 20,20,80,60
import snapshot from graphic "Red"
report it, 30, 20
put it into tFirst
export snapshot from graphic "Red" at size 30,20 to tData as PNG
set the text of tFirst to tData
set the rect of tFirst to 0,100,30,120
report tFirst, 15, 10
delete tFirst
export snapshot from rect 0,0,50,50 of this card to file "part.png" as PNG
import paint from file "part.png"
report it, 10, 10
report it, 40, 40
delete it
create group "G"
set the lockLocation of group "G" to true
set the rect of group "G" to 90,10,150,70
create image "Pic" in group "G"
set the rect of image "Pic" to 100,20,140,60
repeat 1600 times
  put numToByte(0) & numToByte(0) & numToByte(0) & numToByte(255) after tBlue
end repeat
set the imageData of image "Pic" to tBlue
set the visible of group "G" to false
import snapshot from group "G"
report it, 30, 30
report it, 2, 2
delete it
create field "Typed"
set the rect of field "Typed" to 200,20,300,60
set the textSize of field "Typed" to 30
put "MMMM" into field "Typed"
import snapshot from field "Typed"
put the imageData of it into tData
put the alphaData of it into tSolid
put 0 into tDark
repeat with i = 0 to length(tData) div 4 - 1
  if byteToNum(byte i * 4 + 2 of tData) < 90 and byteToNum(byte i + 1 of tSolid) > 200 then add 1 to tDark
end repeat
put "typed" && (tDark > 200) & return after field "Out"
delete it
create card
set the backColor of this card to "0,128,0"
put the long id of this card into tCard
go to first card
import snapshot from tCard
report it, 0, 0
delete it
put "done" after field "Out"`);
  const text = `document.querySelector('[data-name="Out"]')?.value ?? ""`;
  await page.waitFor(`(${text}).includes("done")`, { what: "the snapshots" });
  const lines = (await page.eval(text)).trim().split("\n");
  const [w, h] = [await page.eval(`document.querySelector(".xt-top .xt-card").offsetWidth`), await page.eval(`document.querySelector(".xt-top .xt-card").offsetHeight`)];
  assert.deepEqual(lines, [
    "60x40 255,0,0,255",
    "30x20 255,0,0,255",
    "50x50 255,255,255,255",
    "50x50 255,0,0,255",
    "60x60 0,0,255,255",
    "60x60 0,0,0,0",
    "typed true",
    `${w}x${h} 0,128,0,255`,
    "done",
  ]);
});

test("a GIF stands still, plays on, and plays from a frame", { skip }, async () => {
  // IMG-15: what the page shows, read from the screen's own picture.
  const page = await pageWith(`create image "Car"
set the rect of image "Car" to 0,0,2,2
set the text of image "Car" to base64Decode("R0lGODlhAgACAIEAAP8AAAD/AAAA/wAAACH5BAQUAAAALAAAAAACAAIAAAIEBEEQBQAh+QQEFAAAACwAAAAAAgACAAACBAzDMAUAIfkEBBQAAAAsAAAAAAIAAgAAAgQURVEFADs=")
set the repeatCount of image "Car" to 0
set the currentFrame of image "Car" to 2`);
  const src = `document.querySelector('[data-name="Car"]').src`;
  const shown = () =>
    page.eval(`(async () => {
      const img = new Image();
      img.src = ${src};
      await img.decode();
      const c = document.createElement("canvas").getContext("2d");
      c.drawImage(img, 0, 0);
      return [...c.getImageData(0, 0, 1, 1).data].join();
    })()`);
  assert.match(await page.eval(src), /^data:image\/png/);
  assert.equal(await shown(), "0,255,0,255");
  // Playing on from the third: a GIF again, with that frame first.
  const playing = await pageWith(`create image "Car"
set the rect of image "Car" to 0,0,2,2
set the text of image "Car" to base64Decode("R0lGODlhAgACAIEAAP8AAAD/AAAA/wAAACH5BAQUAAAALAAAAAACAAIAAAIEBEEQBQAh+QQEFAAAACwAAAAAAgACAAACBAzDMAUAIfkEBBQAAAAsAAAAAAIAAgAAAgQURVEFADs=")
set the currentFrame of image "Car" to 3`);
  const first = await playing.eval(`(async () => {
    const img = document.querySelector('[data-name="Car"]');
    const bytes = await (await fetch(img.src)).blob();
    const decoder = new ImageDecoder({ type: "image/gif", data: bytes.stream() });
    const found = [];
    for (let i = 0; i < 3; i++) {
      const { image } = await decoder.decode({ frameIndex: i });
      const c = new OffscreenCanvas(2, 2).getContext("2d");
      c.drawImage(image, 0, 0);
      found.push([...c.getImageData(0, 0, 1, 1).data].join());
    }
    return [...found, decoder.tracks.selectedTrack.repetitionCount === Infinity].join(" ");
  })()`);
  assert.equal(first, "0,0,255,255 255,0,0,255 0,255,0,255 true");
});

test("an SVG picture is exported as pixels", { skip }, async () => {
  // DRW-8: at the size it is shown, though it is hidden.
  const page = await pageWith(`create image "Star"
set the rect of image "Star" to 0,0,40,20
set the visible of image "Star" to false
set the svgXML of image "Star" to "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 4 2'><rect width='2' height='2' fill='#ff0000'/></svg>"
export image "Star" to tFile as PNG
create image "Copy"
set the rect of image "Copy" to 0,0,40,20
set the text of image "Copy" to tFile
put the alphaData of image "Copy" into tAlpha
put byteToNum(byte 10 * 40 * 4 + 5 * 4 + 2 of the imageData of image "Copy") && byteToNum(byte 406 of tAlpha) && byteToNum(byte 431 of tAlpha) && char 2 to 4 of tFile`);
  await waitForMessage(page, "255 255 0 PNG");
});

test("an image's centerRect stretches its middle and keeps its corners", { skip }, async () => {
  // IMG-18: a red picture, 5 by 5, with a blue pixel in the middle, shown
  // 25 by 15: only the middle row and column grow, so the blue is 21 by 11.
  // A snapshot shows what the page draws.
  const page = await pageWith(`create image "Box"
set the rect of image "Box" to 0,0,5,5
put numToByte(0) & numToByte(255) & numToByte(0) & numToByte(0) into tRed
put numToByte(0) & numToByte(0) & numToByte(0) & numToByte(255) into tBlue
repeat with i = 1 to 25
  if i is 13 then put tBlue after tData else put tRed after tData
end repeat
set the imageData of image "Box" to tData
set the resizeQuality of image "Box" to "normal"
try
  set the centerRect of image "Box" to "1,2"
catch e
  put char 1 to 27 of e
end try
set the centerRect of image "Box" to "2, 2,3,3"
put the centerRect of image "Box"
set the rect of image "Box" to 0,0,25,15
import snapshot from image "Box"
put the imageData of it into tShown
set the itemDelimiter to ";"
repeat for each item p in "0,0;2,2;21,11;22,11;21,12;12,1;1,7;24,14"
  set the itemDelimiter to ","
  put (item 2 of p * 25 + item 1 of p) * 4 into n
  if byteToNum(byte n + 4 of tShown) < 50 then
    put "R" after tSeen
  else if byteToNum(byte n + 2 of tShown) < 50 then
    put "B" after tSeen
  else
    put "." after tSeen
  end if
  set the itemDelimiter to ";"
end repeat
put tSeen`);
  await waitForMessage(page, "2,2,3,3");
  await waitForMessage(page, "RBBBBRRR");
});

/** A PNG of this size as base64, every pixel but its first gray noise, which
 *  doesn't compress; the first is `color`. */
function noisePng(width, height, color) {
  const raw = Buffer.alloc((width * 3 + 1) * height);
  let seed = 7;
  for (let i = 0; i < raw.length; i++) {
    seed = (Math.imul(seed, 1103515245) + 12345) | 0;
    raw[i] = i % (width * 3 + 1) ? (seed >>> 16) & 255 : 0;
  }
  raw.set(color, 1);
  const chunk = (type, data) => {
    const body = Buffer.concat([Buffer.from(type), data]);
    const out = Buffer.alloc(body.length + 8);
    out.writeUInt32BE(data.length);
    body.copy(out, 4);
    out.writeUInt32BE(crc32(body), body.length + 4);
    return out;
  };
  const head = Buffer.from([0, 0, 0, 0, 0, 0, 0, 0, 8, 2, 0, 0, 0]);
  head.writeUInt32BE(width, 0);
  head.writeUInt32BE(height, 4);
  const signature = Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]);
  return Buffer.concat([signature, chunk("IHDR", head), chunk("IDAT", deflateSync(raw)), chunk("IEND", Buffer.alloc(0))]).toString("base64");
}

test("a large picture keeps one Blob URL, never blinks as it changes, and is let go (IMG-23)", { skip }, async () => {
  const [red, blue] = [noisePng(300, 200, [255, 0, 0]), noisePng(300, 200, [0, 0, 255])];
  const page = await pageWith(`global gRed, gBlue
set the topLeft of this stack to 560,160
put base64Decode("${red}") into gRed
put base64Decode("${blue}") into gBlue
create image "Big"
set the rect of image "Big" to 10,10,310,210
set the text of image "Big" to gRed
create button "Move"
set the rect of button "Move" to 10,220,90,244
set the script of button "Move" to "on mouseUp; set the left of me to the left of me + 5; put moved; end mouseUp"
create button "Flip"
set the rect of button "Flip" to 200,220,280,244
set the script of button "Flip" to "on mouseUp" & return & "global gRed, gBlue" & return & "repeat 20 times" & return & "set the text of image 1 to gBlue" & return & "wait 25 milliseconds" & return & "set the text of image 1 to gRed" & return & "wait 25 milliseconds" & return & "end repeat" & return & "put flipped" & return & "end mouseUp"
create button "Shot"
set the rect of button "Shot" to 300,220,380,244
set the script of button "Shot" to "on mouseUp" & return & "export snapshot from image 1 to tData as PNG" & return & "create image" & return & "set the text of it to tData" & return & "put byteToNum(byte 2 of the imageData of it) & comma & byteToNum(byte 3 of the imageData of it) & comma & byteToNum(byte 4 of the imageData of it)" & return & "delete it" & return & "save this stack as" && quote & "big.xtstack.html" & quote & return & "put" && quote & "blo" & quote && "&" && quote & "b:" & quote && "is in url" && quote & "file:big.xtstack.html" & quote & return & "end mouseUp"
create button "Delete"
set the rect of button "Delete" to 100,220,190,244
set the script of button "Delete" to "on mouseUp; delete image 1; put deleted; end mouseUp"
`);
  const big = `document.querySelector('[data-name="Big"]')`;
  await page.waitFor(`${big}?.naturalWidth === 300`, { what: "the picture" });
  const url = await page.eval(`${big}.src`);
  assert.match(url, /^blob:/);
  // A canvas can read it (IMG-4 needs that).
  assert.equal(
    await page.eval(`(() => { const c = document.createElement("canvas").getContext("2d"); c.drawImage(${big}, 0, 0); return [...c.getImageData(0, 0, 1, 1).data].join(); })()`),
    "255,0,0,255",
  );
  await page.click('[data-name="Move"]');
  await waitForMessage(page, "moved");
  assert.equal(await page.eval(`${big}.src`), url, "a redraw keeps the URL");
  // Changed 40 times: no frame is drawn while the picture isn't loaded.
  await page.eval(`(() => {
    window.frames = { all: 0, empty: 0, urls: new Set() };
    const look = () => {
      const img = ${big};
      if (img) { frames.all++; frames.urls.add(img.src); if (!(img.complete && img.naturalWidth)) frames.empty++; }
      window.looking = requestAnimationFrame(look);
    };
    look();
  })()`);
  await page.click('[data-name="Flip"]');
  await waitForMessage(page, "flipped", 15000);
  const seen = JSON.parse(await page.eval(`cancelAnimationFrame(looking), JSON.stringify({ all: frames.all, empty: frames.empty, urls: frames.urls.size })`));
  assert.ok(seen.urls > 10, JSON.stringify(seen));
  assert.equal(seen.empty, 0, JSON.stringify(seen));
  // Snapshots and saved files hold the picture, not an address.
  await page.click('[data-name="Shot"]');
  await waitForMessage(page, "255,0,0");
  await waitForMessage(page, "false");
  // The first URL has gone by now or soon; the last goes with the image.
  const gone = (address) => `fetch(${JSON.stringify(address)}).then(() => false, () => true)`;
  await page.waitFor(gone(url), { what: "the first URL to be revoked" });
  const last = await page.eval(`${big}.src`);
  assert.equal(await page.eval(gone(last)), false);
  await page.click('[data-name="Delete"]');
  await page.waitFor(gone(last), { what: "the last URL to be revoked" });
});

test("a page plays instruments with its own synthesizer, and so does a standalone (SBK-14)", { skip }, async () => {
  // The browser is muted, so this measures the sound instead: how loud, and
  // whether an A is an A (440 Hz), from what goes into the speakers.
  // The synthesizer's sound all goes through its one compressor.
  const keep = `{
    const make = BaseAudioContext.prototype.createDynamicsCompressor;
    BaseAudioContext.prototype.createDynamicsCompressor = function () {
      return (globalThis.lastOne = make.call(this));
    };
  }`;
  const measure = `(async () => {
    const { context } = lastOne;
    const meter = context.createAnalyser();
    meter.fftSize = 16384;
    lastOne.connect(meter);
    await new Promise((r) => setTimeout(r, 700));
    const bins = new Float32Array(meter.frequencyBinCount);
    meter.getFloatFrequencyData(bins);
    let top = 0;
    for (let i = 1; i < bins.length; i += 1) if (bins[i] > bins[top]) top = i;
    return [bins[top], (top * context.sampleRate) / meter.fftSize];
  })()`;
  const page = await pageWith(`create stack "Tune"
create button "Go"
set the script of button "Go" to "on mouseUp" & return & "play " & quote & "a4w a4w" & quote & " with instrument " & quote & "Flute" & quote & return & "set the label of me to the sound" & return & "end mouseUp"
save this stack as "tune.xtstack.html"
put "saved"`);
  await messages(page);
  const plays = `[...document.querySelectorAll(".xt-button")].some((b) => b.textContent === "MIDI")`;
  await page.eval(keep);
  await page.click('[data-name="Go"]');
  await page.waitFor(plays, { what: "the music to play" });
  const [loud, pitch] = await page.eval(measure);
  assert.ok(loud > -60 && Math.abs(pitch - 440) < 8, `${loud} dB at ${pitch} Hz`);
  // It carries the synthesizer inside, with its license; a stack without
  // music doesn't.
  const html = await page.eval(`xtStandaloneFor("tune.xtstack.html", "", xtSynthText)`);
  assert.ok(html.includes("Apache License"));
  const file = join(mkdtempSync(join(dir, "alone-")), "Tune.html");
  writeFileSync(file, html);
  const app = await browser.open(pathToFileURL(file).href);
  await app.waitFor(`document.title === "Tune"`, { what: "the stack to open", timeout: 10000 });
  await app.eval(keep);
  await app.click(".xt-button");
  await app.waitFor(plays, { what: "the music to play" });
  assert.ok((await app.eval(measure))[0] > -60, "the standalone is silent");
});

test("a page plays with a sound bank from its files, and so does a standalone (SBK-2)", { skip }, async () => {
  // As above, measured. The bank's one instrument is a sine wave, so what is
  // heard at an A is 440 Hz and nothing else.
  const listen = `(() => {
    const connect = AudioNode.prototype.connect;
    AudioBufferSourceNode.prototype.connect = function (to, ...more) {
      if (!globalThis.bankMeter) {
        globalThis.bankMeter = this.context.createAnalyser();
        bankMeter.fftSize = 16384;
      }
      connect.call(this, bankMeter);
      return connect.call(this, to, ...more);
    };
  })()`;
  const measure = `(async () => {
    await new Promise((r) => setTimeout(r, 900));
    const bins = new Float32Array(bankMeter.frequencyBinCount);
    bankMeter.getFloatFrequencyData(bins);
    let top = 0;
    for (let i = 1; i < bins.length; i += 1) if (bins[i] > bins[top]) top = i;
    return [bins[top], (top * bankMeter.context.sampleRate) / bankMeter.fftSize];
  })()`;
  const bank = readFileSync(new URL("../crates/xt-synth/tests/sine.sf2", import.meta.url)).toString("base64");
  const page = await pageWith(`create stack "Bank"
create button "Go"
set the script of button "Go" to "on mouseUp" & return & "put base64Decode(" & quote & "${bank}" & quote & ") into url " & quote & "binfile:/sine.sf2" & quote & return & "play " & quote & "a4w a4w" & quote & " from soundBank " & quote & "/sine.sf2" & quote & " with instrument 1" & return & "set the label of me to the sound" & return & "end mouseUp"
save this stack as "bank.xtstack.html"
put "saved"`);
  await messages(page);
  const plays = `[...document.querySelectorAll(".xt-button")].some((b) => b.textContent === "MIDI")`;
  await page.eval(listen);
  await page.click('[data-name="Go"]');
  await page.waitFor(plays, { what: "the music to play" });
  const [loud, pitch] = await page.eval(measure);
  assert.ok(loud > -60 && Math.abs(pitch - 440) < 8, `${loud} dB at ${pitch} Hz`);
  // It carries the player inside, with its license.
  const html = await page.eval(`xtStandaloneFor("bank.xtstack.html", "", "", xtSoundBankText)`);
  assert.ok(html.includes("Nobuaki Tanaka"));
  const file = join(mkdtempSync(join(dir, "bank-")), "Bank.html");
  writeFileSync(file, html);
  const app = await browser.open(pathToFileURL(file).href);
  await app.waitFor(`document.title === "Bank"`, { what: "the stack to open", timeout: 10000 });
  await app.eval(listen);
  await app.click(".xt-button");
  await app.waitFor(plays, { what: "the music to play" });
  const [alone, same] = await app.eval(measure);
  assert.ok(alone > -60 && Math.abs(same - 440) < 8, `${alone} dB at ${same} Hz`);
});

test("a page opened from disk loads SQLite for a database, and so does a standalone (DB-6)", { skip }, async () => {
  // bundle.mjs wrote xt-database.js beside the page, if it is built.
  const page = await pageWith(`put openDatabase("sqlite", "/support/visits.db") into d
if d is an integer then
executeSQL d, "create table if not exists visits (n)"
executeSQL d, "insert into visits values (1)"
put "visits" && dataFromQuery(,, d, "select count(*) from visits")
closeDatabase d
else put d
create stack "Data"
create button "Go"
set the script of button "Go" to "on mouseUp" & return & "put openDatabase(" & quote & "sqlite" & quote & comma & quote & ":memory:" & quote & ") into d" & return & "set the label of me to dataFromQuery(,, d, " & quote & "select 6*7" & quote & ")" & return & "end mouseUp"
save this stack as "data.xtstack.html"`);
  const said = await messages(page);
  if (said[0]?.startsWith("revdberr") && !process.env.REQUIRE_DATABASE) return;
  assert.equal(said[0], "visits 1");
  // The browser keeps it: a page opened again finds the record.
  const kept = await page.eval(`Object.keys(localStorage).some((k) => k.endsWith("/support/visits.db"))`);
  assert.equal(kept, true);
  // A standalone of a stack that opens databases carries SQLite inside.
  const html = await page.eval(`xtStandaloneFor("data.xtstack.html", xtDatabaseText)`);
  const file = join(mkdtempSync(join(dir, "alone-")), "Data.html");
  writeFileSync(file, html);
  const app = await browser.open(pathToFileURL(file).href);
  await app.waitFor(`document.title === "Data"`, { what: "the stack to open", timeout: 10000 });
  await app.click(".xt-button");
  await app.waitFor(`[...document.querySelectorAll(".xt-button")].some((b) => b.textContent === "42")`, { what: "the database's answer" });
});
