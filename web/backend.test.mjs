// Tests of the HTML5 backend's logic in Node.js: views from the real
// WebAssembly engine turned into element descriptions, and events sent
// back. Build the engine first (see web/test.mjs).

import { test } from "node:test";
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { XtEngine } from "../crates/xt-wasm/js/xt.mjs";
import { tabStops, tabColumns, describe as describeView, describeWindows, findShortcut, shortcutKey, shortcutText, menuTree, parseDecorations, parseRect, cssColor, parsePoints, parsePathHandles, shapePath, runCss, resizedRect, stretchPoints, nearLine, blending, cursorCss, showCursor, penPath, mediaSpan, videoSite, siteEvent, siteCommand, effectsFilter, gradientAt, gradientPixels, partOpacity } from "./backend.mjs";
import { applyTextZoom, fontStack, measureTextZoom, scaledPx, setPseudoFonts } from "./fonts.mjs";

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

test("a LiveCode Builder widget is drawn as a gray box", async () => {
  // OXT-13
  const { e } = await engineWith(`create widget "Piano" as "org.example.piano"\ncreate part "Plain"`);
  const { parts } = describeView(e.view());
  assert.equal(parts[0].style.background, "#808080");
  assert.notEqual(parts[1].style.background, "#808080");
});

test("a button's style chooses how it is drawn", async () => {
  // BTN-4: HyperCard's styles, in any case; one it doesn't know is standard.
  const styles = ["transparent", "Opaque", "rectangle", "roundRect", "shadow", "oval", "default", "standard", "sparkly"];
  const { e } = await engineWith(styles.map((s) => `create button "${s}"\nset the style of button "${s}" to "${s}"`).join("\n"));
  const { parts } = describeView(e.view());
  assert.deepEqual(
    parts.map((p) => p.buttonStyle),
    ["transparent", "opaque", "rectangle", "roundrect", "shadow", "oval", "default", "standard", "standard"],
  );
  // The theme's colors come inline; a style leaves out what it doesn't draw.
  const [transparent, opaque, rectangle] = parts;
  assert.equal(transparent.style.borderColor, "transparent");
  assert.equal(transparent.style.background, "transparent");
  assert.equal(opaque.style.borderColor, "transparent");
  assert.notEqual(opaque.style.background, "transparent");
  assert.notEqual(rectangle.style.borderColor, "transparent");
});

test("the default button is marked, by its style or its default property", async () => {
  // BTN-6: either way gets the ring; others don't.
  const { e } = await engineWith(`create button "OK"
set the style of button "OK" to "default"
create button "Save"
set the default of button "Save" to true
create button "Cancel"
create button "No"
set the default of button "No" to false`);
  const { parts } = describeView(e.view());
  assert.deepEqual(parts.map((p) => p.isDefault), [true, true, false, false]);
  // HyperCard's default style has the ring; the default property gets the
  // accent fill, unless the stack is a HyperCard one (HCAddressing).
  assert.deepEqual(parts.map((p) => [!!p.defaultRing, !!p.defaultFill]), [[true, false], [false, true], [false, false], [false, false]]);
  const hc = await engineWith(`set the HCAddressing of this stack to true
create button "Save"
set the default of button "Save" to true
create button "Own"
set the default of button "Own" to true
set the backColor of button "Own" to "red"`);
  const [save, own] = describeView(hc.e.view()).parts;
  assert.deepEqual([save.defaultRing, save.defaultFill], [true, false]);
  assert.equal(own.defaultRing, true);
  const plain = await engineWith(`create button "Own"
set the default of button "Own" to true
set the backColor of button "Own" to "red"`);
  assert.equal(describeView(plain.e.view()).parts[0].defaultFill, false);
});

test("a rectangle button with threeD is beveled in its top and bottom colors", async () => {
  // BTN-7, as OpenXTalk draws one (OXT-Beyond 9.7.1, 2026-12-11): top and
  // left in the topColor, bottom and right in the bottomColor, borderWidth
  // wide (2 unless set); swapped while pressed; none without a border.
  const { e } = await engineWith(`create button "Bevel"
set the style of it to "rectangle"
set the threeD of it to true
set the borderWidth of it to 9
set the topColor of it to "#4BA62F"
set the bottomColor of it to "#7F0000"
create button "Pressed"
set the style of it to "rectangle"
set the threeD of it to true
set the topColor of it to "#4BA62F"
set the bottomColor of it to "#7F0000"
set the hilite of it to true
create button "Flat"
set the style of it to "rectangle"
set the threeD of it to false
create button "New rectangle"
set the style of it to "rectangle"
create button "No border"
set the style of it to "rectangle"
set the threeD of it to true
set the showBorder of it to false
create button "Standard 3D"
set the threeD of it to true`);
  const [bevel, pressed, flat, fresh, none, standard] = describeView(e.view()).parts;
  assert.equal(bevel.style.borderWidth, "9px");
  assert.equal(bevel.style.borderColor, "#4BA62F #7F0000 #7F0000 #4BA62F");
  assert.equal(bevel.bevel, true);
  assert.equal(pressed.style.borderWidth, "2px");
  assert.equal(pressed.style.borderColor, "#7F0000 #4BA62F #4BA62F #7F0000");
  assert.ok(!flat.bevel && flat.style.borderWidth === "2px");
  // PRT-18: a new rectangle button is beveled, as OXT's threeD is true.
  assert.equal(fresh.bevel, true);
  assert.equal(none.style.borderColor, "transparent");
  assert.ok(!none.bevel && !standard.bevel);
});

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
  // Push buttons highlight while pressed unless autoHilite is false.
  assert.equal(byName.Go.autoHilite, true);
  assert.equal(byName.Notes.tag, "textarea");
  assert.equal(byName.Notes.text, "hello");
  assert.equal(byName.Notes.readOnly, true);
  assert.equal(byName.Level.tag, "input");
  assert.equal(byName.Level.value, 40);
  assert.equal(byName.Level.vertical, true);
  assert.equal(byName.Dot.style.borderRadius, "50%");
  // The engine resolves every color to hex (THM-5).
  assert.equal(byName.Dot.style.background, "#FF0000");
  assert.equal(byName.Dot.visible, false);
});

test("autoHilite: push buttons show a press unless it is false", async () => {
  const { e } = await engineWith(`
create button "Plain"
create button "Still"
set the autoHilite of button "Still" to false
`);
  const byName = Object.fromEntries(describeView(e.view()).parts.map((p) => [p.name, p]));
  assert.equal(byName.Plain.autoHilite, true);
  assert.equal(byName.Still.autoHilite, false);
  // The pressed color is the button's hilite color, from the theme.
  assert.match(byName.Plain.vars["--xt-pressed"], /^#[0-9A-F]{6}/i);
});

test("while a graphic is resized, its points stretch as the engine stretches them", async () => {
  // EDM-6, GRC-2: the page draws a resized control again at its new size;
  // a graphic's points must land where the engine puts them on release.
  const { e } = await engineWith(`
create graphic "P"
set the style of graphic "P" to "polygon"
set the points of graphic "P" to "10,10" & return & "61,10" & return & return & "33,47"
put the rect of graphic "P" into tBefore
set the rect of graphic "P" to "30,5,143,118"
`);
  const graphic = Object.values(e.view().parts)[0];
  const engine = graphic.props.points;
  const page = stretchPoints("10,10\n61,10\n\n33,47", parseRect("9,9,62,48"), parseRect("30,5,143,118"));
  assert.equal(page, engine);
  // A line straight across has no height: it moves, never divides by 0.
  assert.equal(stretchPoints("0,5\n10,5", parseRect("0,5,10,5"), parseRect("20,7,40,7")), "20,7\n40,7");
});

test("Option's add-point cursor shows near a line, within its reach", () => {
  // GRC-14: the nearest place on any segment, ends included.
  const line = [[0, 0], [100, 0], [100, 100]];
  assert.equal(nearLine(line, 50, 4, 4.5), true);
  assert.equal(nearLine(line, 50, 6, 4.5), false);
  assert.equal(nearLine(line, 103, 50, 4.5), true);
  assert.equal(nearLine(line, -4, 0, 4.5), true);
  assert.equal(nearLine([[5, 5]], 5, 5, 1), false);
});

test("a group holds its parts, placed relative to it", async () => {
  const { e } = await engineWith(`
create group "Box"
set the lockLocation of group "Box" to true
set the rect of group "Box" to "50,50,250,150"
create button "Inside" in group "Box"
set the rect of button "Inside" of group "Box" to "60,70,160,94"
`);
  const { parts } = describeView(e.view());
  assert.equal(parts.length, 1);
  assert.equal(parts[0].kind, "group");
  assert.deepEqual(parts[0].children[0].box, { left: 10, top: 20, width: 100, height: 24 });
});

test("a group that keeps to a rect cuts off what reaches past it (GRP-7)", async () => {
  const { e } = await engineWith(`
create group "Plain"
create group "Clips"
set the clipsToRect of group "Clips" to true
create group "Bounds"
set the boundingRect of group "Bounds" to "0,0,50,50"
`);
  const { parts } = describeView(e.view());
  assert.deepEqual(parts.map((p) => p.style.overflow), [undefined, "clip", "clip"]);
});

test("a button shows its visitedIcon once it was clicked (BTN-19)", async () => {
  const { e } = await engineWith(`
repeat for each item n in "red,blue"
  create image n
  set the svgXML of image n to "<svg xmlns='http://www.w3.org/2000/svg' width='8' height='8'><rect width='8' height='8' fill='" & n & "'/></svg>"
end repeat
create button "Go"
set the icon of button "Go" to the short id of image "red"
set the visitedIcon of button "Go" to the short id of image "blue"
`);
  const button = () => describeView(e.view()).parts.find((p) => p.kind === "button");
  const before = button();
  assert.equal(e.heard(before.ref, "mouseUp"), true);
  await e.sendEvent(before.ref, "mouseUp");
  assert.equal(e.heard(before.ref, "mouseUp"), false);
  const after = button();
  assert.ok(before.icon && after.icon);
  assert.notEqual(after.icon, before.icon);
});

test("a button's hiliteFill, hiliteBorder, and showHilite (BTN-18)", async () => {
  const { e } = await engineWith(`
repeat for each item n in "Filled,Kept"
  create button n
  set the hiliteColor of button n to "#0000FF"
  set the backColor of button n to "#FFFFFF"
  set the hilite of button n to true
end repeat
set the hiliteFill of button "Kept" to false
create button "Off"
set the style of button "Off" to "checkbox"
set the showHilite of button "Off" to true
create button "On"
set the style of button "On" to "checkbox"
set the showHilite of button "On" to true
set the hilite of button "On" to true
repeat for each item n in "In,Out"
  create button n
  set the style of button n to "rectangle"
  set the threeD of button n to true
  set the topColor of button n to "#FFFFFF"
  set the bottomColor of button n to "#000000"
  set the hilite of button n to true
end repeat
set the hiliteBorder of button "Out" to false
`);
  const [filled, kept, off, on, pushed, out] = describeView(e.view()).parts;
  assert.equal(filled.style.background, "#0000FF");
  assert.equal(kept.style.background, "#FFFFFF");
  assert.equal(kept.vars["--xt-hilite-text"], "#0000FF");
  assert.deepEqual([off.hideBox, on.hideBox], [true, false]);
  assert.equal(pushed.style.borderColor, "#000000 #FFFFFF #FFFFFF #000000");
  assert.equal(out.style.borderColor, "#FFFFFF #000000 #000000 #FFFFFF");
});

test("a group shows an edge only with showBorder", async () => {
  // BKD-4, PRT-18: a plain group has no visible edge, whatever its
  // borderWidth; one with showBorder does, borderWidth pixels wide.
  const { e } = await engineWith(`
create group "Plain"
set the borderWidth of group "Plain" to 5
create group "Boxed"
set the showBorder of group "Boxed" to true
set the borderColor of group "Boxed" to "#00FF00"
create group "Thick"
set the showBorder of group "Thick" to true
set the borderWidth of group "Thick" to 6
`);
  const byName = Object.fromEntries(describeView(e.view()).parts.map((p) => [p.name, p]));
  assert.equal(byName.Plain.style.border, undefined);
  assert.equal(byName.Boxed.style.border, "2px solid #00FF00");
  assert.match(byName.Thick.style.border, /^6px solid/);
});

test("a button's and a field's shadow is flat, offset, and in their shadowColor", async () => {
  // PRT-18: MetaCard's and OpenXTalk's shadow, as the style or the flag.
  const { e } = await engineWith(`
create button "Styled"
set the style of it to "shadow"
create field "Flagged"
set the shadow of it to true
set the shadowOffset of it to -3
set the shadowColor of it to "#FF0000"
create button "Plain"
`);
  const byName = Object.fromEntries(describeView(e.view()).parts.map((p) => [p.name, p]));
  assert.match(byName.Styled.style.boxShadow, /^4px 4px 0 /);
  assert.equal(byName.Flagged.style.boxShadow, "-3px -3px 0 #FF0000");
  assert.equal(byName.Plain.style.boxShadow, undefined);
  // PRT-21: the shadow is inside the rect, and the control smaller.
  const [wide, tall] = [byName.Plain.box.width, byName.Plain.box.height];
  assert.deepEqual([byName.Styled.box.width, byName.Styled.box.height], [wide - 4, tall - 4]);
  assert.deepEqual([byName.Styled.box.left, byName.Styled.box.top], [byName.Plain.box.left, byName.Plain.box.top]);
  const { left, top, right } = byName.Flagged.source.part.props.rect.split(",").map(Number).reduce((o, n, i) => ({ ...o, [["left", "top", "right", "bottom"][i]]: n }), {});
  assert.deepEqual([byName.Flagged.box.left, byName.Flagged.box.top, byName.Flagged.box.width], [left + 3, top + 3, right - left - 3]);
});

test("background parts come first, behind the card's", async () => {
  const { e } = await engineWith(`
create button "Front"
create background "Frame"
create button "Back" in background "Frame"
`);
  const names = describeView(e.view()).parts.map((p) => p.name);
  assert.deepEqual(names, ["Back", "Front"]);
});

test("a click is a mouseUp sent to the part", async () => {
  const { e } = await engineWith(`
create button "Count"
set the script of button "Count" to "on mouseUp; put the short name of the target; pass mouseUp; end mouseUp"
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

test("open stacks become windows framed around their rects", async () => {
  const { e } = await engineWith(`
set the rect of this stack to "100,100,400,300"
set the label of this stack to "Main"
create button "In main"
create stack "Second"
set the rect of this stack to "50,60,250,160"
`);
  const windows = describeWindows(e.view());
  assert.deepEqual(windows.map((w) => [w.title, w.top]), [["Main", false], ["Second", true]]);
  const main = windows[0];
  // The rect is the card area; the frame adds the title bar and a border.
  assert.deepEqual(main.content, { left: 100, top: 100, width: 300, height: 200 });
  assert.deepEqual(main.box, { left: 99, top: 69, width: 302, height: 232 });
  assert.deepEqual(main.parts.map((p) => p.name), ["In main"]);
});

test("palettes stay above ordinary windows, and a modal window above all", async () => {
  const { e } = await engineWith(`
create stack "Tools"
palette stack "Tools"
create stack "Doc"
create stack "Ask"
modal stack "Ask"
`);
  const windows = describeWindows(e.view());
  assert.deepEqual(
    windows.map((w) => `${w.title}:${w.mode}`),
    ["Untitled:toplevel", "Doc:toplevel", "Tools:palette", "Ask:modal"],
  );
  assert.equal(windows.find((w) => w.mode === "palette").titleHeight, 20);
});

test("window actions focus, move, and close", async () => {
  const { e } = await engineWith(`
create stack "Two"
set the script of stack "Two" to "on moveStack; put the rect of me; end moveStack"
`);
  const out = [];
  const handlers = { message: (t) => out.push(t) };
  await e.windowAction({ action: "focus", ref: "stack id 1" }, handlers);
  assert.equal(describeWindows(e.view()).at(-1).title, "Untitled");
  await e.windowAction({ action: "move", ref: "stack id 2", rect: "10,40,210,140" }, handlers);
  assert.deepEqual(out, ["10,40,210,140"]);
  await e.windowAction({ action: "close", ref: "stack id 2" }, handlers);
  // The put above showed the Message Box palette (MSG-3), which stays open.
  assert.deepEqual(describeWindows(e.view()).map((w) => w.title), ["Untitled", "Message Box"]);
});

test("the screen size reaches the screenRect", async () => {
  const e = await XtEngine.instantiate(wasmBytes);
  e.setScreen(800, 480.4);
  const out = [];
  await e.runScript("put the screenRect", { message: (t) => out.push(t) });
  assert.deepEqual(out, ["0,0,800,480"]);
});

test("menu items become a tree", () => {
  const tree = menuTree([
    { label: "New", depth: 0 },
    { label: "Recent", depth: 0 },
    { label: "a.txt", depth: 1 },
    { label: "deep", depth: 2 },
    { label: "b.txt", depth: 1 },
    { label: "Quit", depth: 0 },
  ]);
  assert.deepEqual(tree.map((n) => n.label), ["New", "Recent", "Quit"]);
  assert.deepEqual(tree[1].children.map((n) => n.label), ["a.txt", "b.txt"]);
  assert.deepEqual(tree[1].children[0].children.map((n) => n.label), ["deep"]);
});

test("menu buttons carry their parsed items and mode", async () => {
  const { e } = await engineWith(`
create button "Size"
set the style of button "Size" to "menu"
set the menuMode of button "Size" to "option"
set the text of button "Size" to "Small" & return & "(Huge" & return & "-" & return & "!cBold/B"
`);
  const [size] = describeView(e.view()).parts;
  assert.equal(size.menuMode, "option");
  assert.equal(size.label, "Small", "an option menu shows its first item until one is chosen");
  assert.deepEqual(
    size.menu.map((i) => [i.label, i.enabled, i.separator, i.checked, i.shortcut]),
    [
      ["Small", true, false, null, ""],
      ["Huge", false, false, null, ""],
      ["", false, true, null, ""],
      ["Bold", true, false, true, "B"],
    ],
  );
  await e.chooseMenuItem(size.ref, "Bold", {});
  assert.equal(describeView(e.view()).parts[0].label, "Bold");
});

test("a window shows its stack's menubar above the card", async () => {
  const { e } = await engineWith(`
set the rect of this stack to "100,100,400,300"
create group "Menus"
create button "File" in group "Menus"
set the style of button "File" of group "Menus" to "menu"
set the text of button "File" of group "Menus" to "Open"
set the menubar of this stack to "Menus"
set the script of this stack to "on menuPick p; put p; end menuPick"
`);
  const [w] = describeWindows(e.view());
  assert.deepEqual(w.menubar.map((m) => m.label), ["File"]);
  assert.equal(w.parts.length, 0, "the menubar group is not drawn on the card");
  // Title bar 30 and menubar 24 above the card area, plus a 1px border.
  assert.deepEqual(w.box, { left: 99, top: 45, width: 302, height: 256 });
  const out = [];
  await e.chooseMenuItem(w.menubar[0].ref, "Open", { message: (t) => out.push(t) });
  assert.deepEqual(out, ["Open"]);
});

test("HyperCard menus appear in the window's menubar and send their messages", async () => {
  const { e } = await engineWith(`
create menu "Fun"
put "Say hello,Flip" into menu "Fun" with menuMessages "sayHello,flip heads"
set the script of this stack to "on sayHello; put hello; end sayHello; on flip side; put side; end flip"
`);
  const [w] = describeWindows(e.view());
  assert.deepEqual(w.menubar.map((m) => m.label), ["Fun"]);
  assert.deepEqual(w.menubar[0].items.map((i) => i.label), ["Say hello", "Flip"]);
  const out = [];
  await e.chooseMenuItem(w.menubar[0].ref, "Flip", { message: (t) => out.push(t) });
  assert.deepEqual(out, ["heads"]);
});

test("decorations by mode, by list, or none", () => {
  const on = (d) => Object.keys(d).filter((k) => d[k]);
  assert.deepEqual(on(parseDecorations("default", "toplevel")), ["frame", "title", "close", "minimize", "maximize"]);
  assert.deepEqual(on(parseDecorations("default", "palette")), ["frame", "title", "close"]);
  assert.deepEqual(on(parseDecorations("default", "modal")), ["frame", "title"]);
  assert.deepEqual(on(parseDecorations("title, close", "toplevel")), ["frame", "title", "close"]);
  assert.deepEqual(on(parseDecorations("", "toplevel")), []);
});

test("a frameless window sits exactly on its rect", async () => {
  const { e } = await engineWith(`
set the rect of this stack to "10,20,210,120"
set the decorations of this stack to empty
`);
  const [w] = describeWindows(e.view());
  assert.equal(w.decorations.frame, false);
  assert.equal(w.titleHeight, 0);
  assert.deepEqual(w.box, { left: 10, top: 20, width: 200, height: 100 });
});

test("resize, minimize, and restore through the engine", async () => {
  const { e } = await engineWith(`
set the rect of this stack to "0,0,300,200"
set the script of this stack to "on resizeStack w, h; put w & comma & h; end resizeStack; on iconifyStack; put down; end iconifyStack; on unIconifyStack; put up; end unIconifyStack"
`);
  const out = [];
  const handlers = { message: (t) => out.push(t) };
  await e.windowAction({ action: "resize", ref: "stack id 1", rect: "0,0,400,250" }, handlers);
  await e.windowAction({ action: "minimize", ref: "stack id 1" }, handlers);
  assert.equal(describeWindows(e.view())[0].iconic, true);
  await e.windowAction({ action: "restore", ref: "stack id 1" }, handlers);
  assert.equal(describeWindows(e.view())[0].iconic, false);
  assert.deepEqual(out, ["400,250", "down", "up"]);
  assert.equal(describeWindows(e.view())[0].resizable, true);
});

test("a shortcut key finds its item in the front window's menubar", async () => {
  const { e } = await engineWith(`
create menu "Edit"
put "Copy,Paste" into menu "Edit"
set the commandChar of menuItem "Paste" of menu "Edit" to "V"
set the commandChar of menuItem "Copy" of menu "Edit" to "C"
set the enabled of menuItem "Copy" of menu "Edit" to false
`);
  const view = e.view();
  const [w] = describeWindows(view);
  assert.deepEqual(findShortcut(view, "v"), { ref: w.menubar[0].ref, choice: "2" });
  assert.equal(findShortcut(view, "c"), null, "a disabled item has no shortcut");
  assert.equal(findShortcut(view, "x"), null);
});

test("a shortcut key finds its item in the screen's menubar, but leaves typing its own keys", async () => {
  const { e } = await engineWith(`
create group "Menus"
create button "Edit" in group "Menus"
set the style of button "Edit" to "menu"
set the text of button "Edit" to "Copy/C" & return & "Find.../F"
set the defaultMenubar to the long id of group "Menus"
`);
  const view = e.view();
  assert.equal(findShortcut(view, "c")?.choice, "1");
  assert.equal(findShortcut(view, "c", true), null);
  assert.equal(findShortcut(view, "f", true)?.choice, "2");
});

test("a shortcut matches only with its own modifiers, and shows them (MNU-41)", async () => {
  const { e } = await engineWith(`
create group "Menus"
create button "Edit" in group "Menus"
set the style of button "Edit" to "menu"
set the text of button "Edit" to "Undo/Z" & return & "Redo/^@Z" & return & "Next/%#N"
set the defaultMenubar to the long id of group "Menus"
`);
  const view = e.view();
  const cmd = (more = {}) => ({ metaKey: true, ctrlKey: false, altKey: false, shiftKey: false, ...more });
  const ctrl = (more = {}) => ({ metaKey: false, ctrlKey: true, altKey: false, shiftKey: false, ...more });
  // On a Mac: Command-Z, Shift-Command-Z, Control-Option-N.
  assert.equal(findShortcut(view, "z", false, cmd(), true)?.choice, "1");
  assert.equal(findShortcut(view, "z", false, cmd({ shiftKey: true }), true)?.choice, "2");
  assert.equal(findShortcut(view, "n", false, { ctrlKey: true, altKey: true }, true)?.choice, "3");
  assert.equal(findShortcut(view, "n", false, cmd({ altKey: true }), true), null);
  // Elsewhere Command and Control are both the Control key.
  assert.equal(findShortcut(view, "z", false, ctrl({ shiftKey: true }), false)?.choice, "2");
  assert.equal(findShortcut(view, "z", false, cmd(), false), null);
  assert.equal(shortcutText("Z", ["command", "shift"], true), "\u21e7\u2318Z");
  assert.equal(shortcutText("Z", ["command", "shift"], false), "Ctrl+Shift+Z");
  assert.equal(shortcutText("N", ["control", "option"], false), "Ctrl+Alt+N");
});

test("named keys are shortcuts, alone or with modifiers (MNU-42)", async () => {
  const { e } = await engineWith(`
create group "Menus"
create button "Go" in group "Menus"
set the style of button "Go" to "menu"
set the text of button "Go" to "Help/F1" & return & "Back/^Left" & return & "Next/PgDown" & return & "Done/Return"
set the defaultMenubar to the long id of group "Menus"
`);
  const view = e.view();
  const none = { metaKey: false, ctrlKey: false, altKey: false, shiftKey: false };
  // The browser's names, as OXT's.
  assert.equal(shortcutKey({ key: "F1" }), "f1");
  assert.equal(shortcutKey({ key: "ArrowLeft" }), "left");
  assert.equal(shortcutKey({ key: "PageDown" }), "pgdown");
  assert.equal(shortcutKey({ key: "Enter", code: "Enter" }), "return");
  assert.equal(shortcutKey({ key: "Enter", code: "NumpadEnter" }), "enter");
  assert.equal(shortcutKey({ key: "Z" }), "z");
  assert.equal(shortcutKey({ key: "Shift" }), null);
  // F1 alone, not with Command; Left only with it.
  assert.equal(findShortcut(view, "f1", false, none, true)?.choice, "1");
  assert.equal(findShortcut(view, "f1", false, { ...none, metaKey: true }, true), null);
  assert.equal(findShortcut(view, "left", false, { ...none, metaKey: true }, true)?.choice, "2");
  assert.equal(findShortcut(view, "left", false, none, true), null);
  assert.equal(findShortcut(view, "pgdown", false, none, false)?.choice, "3");
  // Shown as the Mac's glyphs, or by name.
  assert.equal(shortcutText("Left", ["command"], true), "\u2318\u2190");
  assert.equal(shortcutText("PgDown", [], true), "\u21df");
  assert.equal(shortcutText("F1", [], true), "F1");
  assert.equal(shortcutText("PgDown", ["command"], false), "Ctrl+PgDown");
});

test("cards and parts are drawn with the engine's light theme colors", async () => {
  const { e } = await engineWith(`
create button "B"
set the rect of button "B" to "10,10,90,34"
create field "F"
set the rect of field "F" to "10,40,190,90"
`);
  const [w] = describeWindows(e.view());
  assert.equal(w.appearance, "light");
  assert.equal(w.card.background, "#FFFFFF");
  assert.equal(w.card.color, "#1D1D1F");
  const [button, field] = w.parts;
  assert.equal(button.style.background, "#F0F0F2");
  assert.equal(button.style.colorScheme, "light");
  assert.equal(field.style.background, "#FFFFFF");
  assert.equal(field.vars["--xt-selection"], "#B3D1FF");
});

test("a dark stack draws dark, and set colors win over the theme", async () => {
  const { e } = await engineWith(`
create button "B"
create field "F"
set the stackAppearance of this stack to "dark"
set the backColor of button "B" to "navy"
`);
  const [w] = describeWindows(e.view());
  assert.equal(w.appearance, "dark");
  assert.equal(w.card.background, "#1E1E20");
  const [button, field] = w.parts;
  assert.equal(button.style.background, "#000080", "navy, as hex");
  assert.equal(button.style.color, "#ECECF0");
  assert.equal(field.style.background, "#2A2A2D");
  assert.equal(field.style.colorScheme, "dark");
});

test("a system stack follows the host's appearance", async () => {
  const { e } = await engineWith(`create button "B"`);
  e.setHostInfo({ appearance: "dark" });
  const [w] = describeWindows(e.view());
  assert.equal(w.appearance, "dark");
  assert.equal(w.card.background, "#1E1E20");
});

test("an image showing a QuickDraw picture's file has it made PNG", async () => {
  // IMG-22: no browser draws PICT, so the page fetches the file and shows
  // the PNG the engine makes of it; other files the browser loads itself.
  const { e } = await engineWith(`
create image "Old"
set the filename of image "Old" to "pictures/Square.PICT"
create image "New"
set the filename of image "New" to "pictures/square.png"
`);
  const [w] = describeWindows(e.view());
  const [old, now] = w.parts;
  assert.equal(old.tag, "img");
  assert.equal(old.pictFile, "pictures/Square.PICT");
  assert.equal(old.src, undefined);
  assert.equal(now.src, "pictures/square.png");
  assert.equal(now.pictFile, undefined);
});

test("an image with its picture kept in the stack is drawn from it", async () => {
  const png = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==";
  const { e } = await engineWith(`
create image "Dot"
set the rect of image "Dot" to "10,10,30,30"
set the text of image "Dot" to base64Decode("${png}")
`);
  const [w] = describeWindows(e.view());
  const [image] = w.parts;
  assert.equal(image.tag, "img");
  assert.equal(image.src, `data:image/png;base64,${png}`);
});

test("player callbacks are read as seconds and messages", async () => {
  const { parseCallbacks } = await import("./backend.mjs");
  assert.deepEqual(parseCallbacks("1,first\n2.5, second\nnonsense\n,x\n3,"), [[1, "first"], [2.5, "second"]]);
});

test("a visual effect's cells keep the same points as they open (VFX-8)", async () => {
  const { clipCells } = await import("./backend.mjs");
  assert.equal(clipCells(1, 1, () => 0.5), "polygon(0% 0%, 0% 0%, 100% 0%, 100% 50%, 0% 50%, 0% 0%, 0% 0%)");
  const count = (shown) => clipCells(8, 6, () => shown).split(",").length;
  assert.equal(count(0), count(1));
});

test("the native app's own stack is drawn without a frame (STA-4)", async () => {
  const { withoutNativeFrame } = await import("./screen.mjs");
  const view = { windows: { 1: { ref: "stack id 1", decorations: "default" }, 2: { ref: "stack id 9", decorations: "default" } } };
  const drawn = withoutNativeFrame(view, "stack id 9");
  assert.equal(drawn.windows[2].decorations, "");
  assert.equal(drawn.windows[2].resizable, false);
  assert.equal(drawn.windows[1].decorations, "default");
  // It fills its window from the corner, wherever the stack is, and the others
  // are drawn relative to it, where they can be seen (STA-9).
  const { insideWindow } = await import("./screen.mjs");
  const other = { ref: "stack id 5", mode: "toplevel", decorations: "", rect: "100,90,150,120" };
  const far = { ...other, ref: "stack id 6", rect: "900,10,950,40" };
  const own = { ...drawn.windows[2], rect: "90,80,290,180" };
  const inside = insideWindow({ windows: { 1: own, 2: other, 3: far } }, "stack id 9").windows;
  assert.deepEqual(Object.values(inside).map((w) => w.rect), ["0,0,200,100", "10,10,60,40", "150,0,200,30"]);
  // Windows says what its taskbar takes only for the page's own screen (WIN-4).
  const { screenInfo } = await import("./screen.mjs");
  const here = { availLeft: 0, availTop: 0, availWidth: 1400, availHeight: 860 };
  const two = [{ rect: "0,0,1400,900", working: null }, { rect: "1400,0,2400,800", working: null }];
  assert.equal(screenInfo(two, here).workingScreenRects, "0,0,1400,860\n1400,0,2400,800");
  // Each screen's pixel scale, the program's or else the browser's (WIN-31).
  const scaled = [{ rect: "0,0,1400,900", scale: 2 }, { rect: "1400,0,2400,800" }];
  assert.equal(screenInfo(scaled, here).screenPixelScales, `2\n${globalThis.devicePixelRatio || 1}`);
  // Only what is drawn changes, never the engine's view.
  assert.equal(view.windows[2].decorations, "default");
  assert.equal(withoutNativeFrame(view, null), view);
  const [w] = describeWindows({ windows: { 1: { ref: "stack id 9", rect: "0,0,200,100", decorations: "" } } });
  assert.equal(w.decorations.frame, false);
  assert.equal(w.titleHeight, 0);
});

test("the native app's stack takes its real window's size (STA-7)", async () => {
  const { rectToFill } = await import("./screen.mjs");
  assert.equal(rectToFill("10,20,310,220", [300, 200], [400, 250]), "10,20,410,270");
  // With a menubar of 24 pixels drawn above the card.
  assert.equal(rectToFill("10,20,310,220", [300, 224], [300, 324]), "10,20,310,320");
  assert.equal(rectToFill("10,20,310,220", [300, 200], [301, 200]), null);
  // A minimized window has no room.
  assert.equal(rectToFill("10,20,310,220", [300, 200], [0, 0]), null);
});

test("tooltips and button icons reach the element descriptions", async () => {
  // TIP-1, ICN-1.
  const png = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==";
  const { e } = await engineWith(`
create image "Dot"
set the text of image "Dot" to base64Decode("${png}")
create button "Save"
set the toolTip of button "Save" to "Saves the card"
set the icon of button "Save" to the short id of image "Dot"
set the armedIcon of button "Save" to the short id of image "Dot"
create button "Off"
set the icon of button "Off" to the short id of image "Dot"
set the disabledIcon of button "Off" to 4242
set the enabled of button "Off" to false
`);
  const parts = describeView(e.view()).parts;
  const save = parts.find((p) => p.name === "Save");
  assert.equal(save.toolTip, "Saves the card");
  assert.match(save.icon, /^data:image\/png;base64,/);
  assert.equal(save.armedIcon, save.icon);
  // A disabled icon that names no image falls back to the plain icon.
  const off = parts.find((p) => p.name === "Off");
  assert.match(off.icon, /^data:image\/png;base64,/);
  assert.equal(parts.find((p) => p.name === "Dot").toolTip, "");
});

test("lines, polygons, curves, and regular polygons become shapes", async () => {
  // GRC-1, GRC-2.
  assert.deepEqual(parsePoints("10,20\n30,40\n\n50,60", 10, 20), [[[0, 0], [20, 20]], [[40, 40]]]);
  const { e } = await engineWith(`
create graphic "Tri"
set the style of graphic "Tri" to "polygon"
set the points of graphic "Tri" to "10,10" & return & "50,10" & return & "30,40"
create graphic "Hex"
set the style of graphic "Hex" to "regular"
set the polySides of graphic "Hex" to 6
create graphic "Box"
`);
  const parts = describeView(e.view()).parts;
  const tri = parts.find((p) => p.name === "Tri");
  assert.equal(tri.shape.style, "polygon");
  // Points relative to the rect, which fits them with half a line around.
  assert.equal(shapePath(tri.shape), "M1,1L41,1L21,31Z");
  const hex = parts.find((p) => p.name === "Hex");
  assert.equal(hex.shape.sides, 6);
  assert.equal(shapePath(hex.shape).match(/[ML]/g).length, 6);
  // GRC-10: the first corner at 3 o'clock, then clockwise, turned by the
  // angle; as LiveCode draws a triangle in a rect 100 by 50.
  const tri3 = { style: "regular", sides: 3, width: 1, angle: 0, box: { width: 100, height: 50 } };
  assert.equal(shapePath(tri3), "M99.5,25L25.25,46.22L25.25,3.78Z");
  assert.match(shapePath({ ...tri3, angle: 90 }), /^M50,49\.5L/);
  assert.equal(parts.find((p) => p.name === "Box").shape, undefined);
  assert.match(shapePath({ style: "curve", pieces: [[[0, 0], [10, 10], [20, 0]]] }), /^M0,0C/);
});

test("part of an oval is an arc, or with a fill a wedge", () => {
  // GRC-10: counterclockwise from the angle, as in LiveCode: 0 to 90 runs
  // from 3 o'clock up to 12.
  const oval = (props) =>
    describeView({ parts: [{ ref: "graphic id 3 of stack id 1", kind: "graphic", props: { rect: "0,0,100,100", style: "oval", ...props } }] }).parts[0];
  assert.equal(oval({}).shape, undefined);
  const arc = oval({ arcangle: "90" });
  assert.equal(shapePath(arc.shape), "M99.5,50A49.5,49.5 0 0 0 50,0.5");
  const wedge = oval({ arcangle: "270", angle: "45", backcolor: "red" });
  // From 45 degrees, three quarters round, to 315; closed through the middle.
  assert.equal(shapePath(wedge.shape), "M50,50L85,15A49.5,49.5 0 1 0 85,85Z");
});

test("a styled field's runs become styled spans", async () => {
  // STY-8.
  const { e } = await engineWith(`
create field "F"
set the htmlText of field "F" to "<p>a <b>b</b> <font color='red'>c</font> <a href='x'>d</a></p>"
create field "Plain"
`);
  const parts = describeView(e.view()).parts;
  const f = parts.find((p) => p.name === "F");
  assert.equal(f.tag, "div");
  assert.deepEqual(f.runs.map((r) => r.text), ["a ", "b", " ", "c", " ", "d"]);
  assert.equal(f.runs[1].css.fontWeight, "bold");
  // Colors arrive as #RRGGBB, never as names.
  assert.equal(f.runs[3].css.color, "#FF0000");
  assert.equal(f.runs[5].link, "x");
  assert.equal(parts.find((p) => p.name === "Plain").tag, "textarea");
  assert.deepEqual(runCss({ textshift: "-4", textstyle: "underline,strikeout" }), {
    textDecoration: "underline line-through",
    verticalAlign: "4px",
  });
});

test("a field with line settings is drawn a block a line", async () => {
  // PAR-5: over the field's own firstIndent; without any, a textarea.
  const { e } = await engineWith(`
create field "F"
put "a" & return & "b" into field "F"
set the firstIndent of field "F" to 12
set the firstIndent of line 2 of field "F" to -4
set the leftIndent of line 2 of field "F" to 20
set the spaceAbove of line 2 of field "F" to 6
create field "Plain"
`);
  const parts = describeView(e.view()).parts;
  const f = parts.find((p) => p.name === "F");
  assert.equal(f.tag, "div");
  assert.deepEqual(f.runs.map((r) => r.text), ["a\nb"]);
  assert.deepEqual(f.lineCss(1), { textIndent: "12px" });
  assert.deepEqual(f.lineCss(2), { textIndent: "-4px", marginLeft: "20px", paddingTop: "6px" });
  assert.equal(f.lineMark(2), undefined);
  // PAR-9: a list's marker, and room for it at each depth.
  await e.runScript(`set the listStyle of line 1 to 2 of field "F" to "decimal"
set the listDepth of line 2 of field "F" to 2`, { message() {} });
  const list = describeView(e.view()).parts.find((p) => p.name === "F");
  assert.equal(list.lineMark(1), "1.");
  assert.deepEqual(list.lineCss(1), { textIndent: "-24px", marginLeft: "24px" });
  assert.deepEqual(list.lineCss(2), { textIndent: "-24px", marginLeft: "68px", paddingTop: "6px" });
  const plain = parts.find((p) => p.name === "Plain");
  assert.equal(plain.tag, "textarea");
  assert.equal(plain.lineCss, undefined);
});

test("a line's own border, colors, and alignment are its block's (PAR-12)", async () => {
  const { e } = await engineWith(`
create field "F"
put "a" & return & "b" & return & "c" into field "F"
set the backgroundColor of line 1 to 2 of field "F" to "yellow"
set the spaceBelow of line 1 of field "F" to 10
set the spaceAbove of line 2 of field "F" to 6
set the borderWidth of line 2 of field "F" to 2
set the borderColor of line 2 of field "F" to "red"
set the padding of line 2 of field "F" to 3
set the textAlign of line 3 of field "F" to "right"
set the dontWrap of line 3 of field "F" to true
set the tabStops of line 3 of field "F" to "30,90"
set the hidden of line 3 of field "F" to true
`);
  const f = describeView(e.view()).parts.find((p) => p.name === "F");
  // Two margins that meet give the larger: 16 is the 10 below and 6 above.
  const two = f.lineCss(2);
  assert.deepEqual([f.lineCss(1).marginBottom, two.marginTop], ["10px", "16px"]);
  assert.deepEqual([two.border, two.padding, two.backgroundColor], ["2px solid #FF0000", "3px", "#FFFF00"]);
  assert.deepEqual(f.lineCss(3), { textAlign: "right", whiteSpace: "pre", tabSize: "30px", display: "none" });
});

test("text zoomed alone is measured and undone (FNT-6)", () => {
  // A stand-in page that draws text `zoom` times as wide as a canvas does,
  // and no smaller than `min` pixels, as Firefox's settings do.
  const fakeDoc = (zoom, min = 0) => {
    const props = {};
    const width = (font) => {
      const px = Number(/(\d+)px/.exec(font)?.[1]);
      return 15 * 0.6 * px;
    };
    return {
      body: { append() {} },
      documentElement: { style: { getPropertyValue: (k) => props[k] ?? "", setProperty: (k, v) => (props[k] = v) } },
      props,
      createElement(kind) {
        if (kind === "canvas") {
          const g = { font: "", measureText: () => ({ width: width(g.font) }) };
          return { getContext: () => g };
        }
        const el = { style: { cssText: "" }, remove() {} };
        el.getBoundingClientRect = () => {
          const px = Number(/font:(\d+)px/.exec(el.style.cssText)?.[1]);
          return { width: 15 * 0.6 * Math.max(px * zoom, min) };
        };
        return el;
      },
    };
  };
  assert.deepEqual(measureTextZoom(fakeDoc(1)), { zoom: 1, minimum: false });
  const zoomed = fakeDoc(1.3);
  assert.equal(applyTextZoom(zoomed).zoom.toFixed(2), "1.30");
  assert.equal(Number(zoomed.props["--xt-text-scale"]).toFixed(3), (1 / 1.3).toFixed(3));
  // A minimum font size: only small text grows, so there's nothing to undo.
  const least = fakeDoc(1, 12);
  assert.deepEqual(applyTextZoom(least), { zoom: 1, minimum: true });
  assert.equal(least.props["--xt-text-scale"], "1");
  assert.equal(scaledPx(13), "calc(13px * var(--xt-text-scale, 1))");
});

test("a textFont has stand-ins of its own kind", () => {
  // FNT-2.
  assert.match(fontStack("Courier"), /^"Courier", ui-monospace, .*monospace$/);
  assert.match(fontStack("Times"), /^"Times", .*, serif$/);
  assert.match(fontStack("Chicago"), /^"Chicago", system-ui, .*sans-serif$/);
  // CSS's generic names are never quoted, or they would name real fonts.
  assert.match(fontStack("monospace"), /^ui-monospace, .*, monospace$/);
  assert.match(fontStack("serif"), /, serif$/);
  assert.doesNotMatch(fontStack("sans-serif"), /"sans-serif"/);
  // FNT-4: a font named for its use is the system's, and `(Default)` is
  // one of its own, so it doesn't take its owner's font.
  for (const use of ["(Menu)", "(Default)", "(Text)", "(Styled Text)", "(System UI Font - Messages)"]) {
    assert.match(fontStack(use), /^system-ui/, use);
  }
  // FNT-5: the pseudoFonts name the fonts a use stands for, tried in
  // order, then stand-ins of the first one's kind.
  assert.equal(setPseudoFonts({ Menu: "Lucida Grande, Helvetica Neue", Text: "Monaco" }), true);
  assert.equal(setPseudoFonts({ Menu: "Lucida Grande, Helvetica Neue", Text: "Monaco" }), false);
  assert.match(fontStack("(Menu)"), /^"Lucida Grande", "Helvetica Neue", system-ui, /);
  assert.match(fontStack("(text)"), /^"Monaco", ui-monospace, /);
  assert.match(fontStack("(Tooltip)"), /^system-ui/);
  setPseudoFonts({});
  assert.match(fontStack("(Menu)"), /^system-ui/);
  assert.equal(fontStack(""), "");
  assert.doesNotMatch(fontStack('a"; color: red'), /a"; /);
});

test("a script waits for the page to measure a control's text (MSR-1)", async () => {
  const e = await XtEngine.instantiate(wasmBytes);
  const out = [];
  const asked = [];
  const script = `create button "Go"
put the formattedWidth of button "Go" + 1 && the formattedHeight of button "Go"`;
  const measure = async ({ part }) => {
    asked.push(part.kind, part.props.name);
    return "81,23";
  };
  await e.runScript(script, { message: (t) => out.push(t), measure });
  assert.deepEqual(out, ["82 23"]);
  assert.deepEqual(asked, ["button", "Go", "button", "Go"]);
  // Nothing to measure with: the engine's estimate.
  const { out: estimate } = await engineWith(script);
  assert.deepEqual(estimate, ["21 24"]);
});

test("measureText waits for the page to measure the text in the control's font (MSR-2)", async () => {
  const e = await XtEngine.instantiate(wasmBytes);
  const out = [];
  const asked = [];
  const measure = async ({ part }) => {
    asked.push(part.kind, part.measuretext);
    return "37,15";
  };
  await e.runScript(`create button "Go"
put measureText("Hi there", button "Go") && measureText("Hi there", button "Go", "size")`, { message: (t) => out.push(t), measure });
  assert.deepEqual(out, ["37 37,15"]);
  assert.deepEqual(asked, ["button", "Hi there", "button", "Hi there"]);
});

test("an opened window's top goes below the top of the screen it is on (WIN-41)", async () => {
  const { roomAbove } = await import("./screen.mjs");
  const two = "0,25,1400,860\n1400,-500,2400,300";
  const box = (left, top) => ({ left, top, width: 200, height: 100 });
  assert.equal(roomAbove(box(10, 100), 28, two), 0);
  assert.equal(roomAbove(box(10, 53), 28, two), 0);
  assert.equal(roomAbove(box(10, 30), 28, two), 23);
  assert.equal(roomAbove(box(10, -900), 0, two), 925);
  // A screen above the main one has its own top.
  assert.equal(roomAbove(box(1500, -400), 28, two), 0);
  assert.equal(roomAbove(box(1500, -510), 28, two), 38);
  assert.equal(roomAbove(box(10, -900), 28, ""), 0);
});

test("a scrolled window shows its card from that point (WIN-15), and frames are told (WIN-17)", async () => {
  const { frameInfo } = await import("./screen.mjs");
  const part = { ref: "button 1", kind: "button", props: { name: "b", rect: "20,130,180,160" } };
  const w = { ref: "stack 1", rect: "100,200,300,300", mode: "toplevel", scroll: "5,50", card: { ref: "card 1" }, parts: { 1: part } };
  const [drawn] = describeWindows({ windows: { 1: w } });
  assert.deepEqual(drawn.parts[0].box, { left: 15, top: 80, width: 160, height: 30 });
  assert.equal(drawn.card.scroll, "5,50");
  assert.deepEqual(frameInfo({ windows: { 1: w } }), { "frame.stack 1": "1,31,1,1" });
  assert.deepEqual(frameInfo({ windows: { 1: { ...w, decorations: "" } } }, "stack 1", { frame: "0,28,0,0" }), { "frame.stack 1": "0,28,0,0" });
});

test("a hidden page's timers are counted by a worker (TMR-6)", async () => {
  const { after } = await import("./timer.mjs");
  const before = { document: globalThis.document, Worker: globalThis.Worker };
  const asked = [];
  globalThis.document = { hidden: true };
  globalThis.Worker = class {
    postMessage([id, ms]) {
      asked.push(ms);
      setTimeout(() => this.onmessage({ data: id }), 5);
    }
  };
  try {
    const ran = [];
    const cancel = after(60000, () => ran.push("cancelled"));
    cancel();
    // Long before the page's own timer would.
    await new Promise((r) => after(50000, r));
    assert.deepEqual([asked, ran], [[60000, 50000], []]);
    globalThis.document.hidden = false;
    await new Promise((r) => after(1, r));
    assert.equal(asked.length, 2, "a page that shows uses its own timers");
  } finally {
    Object.assign(globalThis, before);
  }
});

test("a field's scrollbars show as its properties say (SCL-1)", async () => {
  const { scrollbarCss } = await import("./backend.mjs");
  assert.deepEqual(scrollbarCss({}), { overflow: "auto", scrollbarWidth: "none" });
  assert.deepEqual(scrollbarCss({ style: "scrolling" }), { overflowY: "scroll", overflowX: "auto" });
  assert.deepEqual(scrollbarCss({ vscrollbar: "false" }), { overflow: "auto", scrollbarWidth: "none" });
  assert.deepEqual(scrollbarCss({ vscrollbar: "true", hscrollbar: "false" }), { overflowY: "scroll", overflowX: "hidden" });
});

test("an arrowhead is the size OpenXTalk draws, not the line's width times over (GRC-17)", async () => {
  const { arrowhead } = await import("./backend.mjs");
  // Line size, arrow size: measured in OXT-Beyond 9.7.1.
  for (const [line, size, tip, back] of [[1, 3, 6, 4], [1, 5, 8, 5], [2, 3, 7, 4], [4, 3, 10, 7], [5, 3, 11, 7], [5, 6, 16, 11], [1, 10, 14, 9], [40, 100, 642, 453], [1, 0, 3, 2]]) {
    assert.deepEqual(arrowhead(line, size), { tip, back }, `line ${line}, arrow ${size}`);
  }
});

test("a window's edges and corners resize it, never below the smallest", async () => {
  // WIN-17: the side across stays where it is.
  const c = { left: 100, top: 50, width: 200, height: 150 };
  assert.deepEqual(resizedRect(c, "se", 10, 20), { left: 100, top: 50, width: 210, height: 170 });
  assert.deepEqual(resizedRect(c, "w", 30, 99), { left: 130, top: 50, width: 170, height: 150 });
  assert.deepEqual(resizedRect(c, "n", 99, -10), { left: 100, top: 40, width: 200, height: 160 });
  assert.deepEqual(resizedRect(c, "nw", 500, 500), { left: 220, top: 160, width: 80, height: 40 });
  assert.deepEqual(resizedRect(c, "e", -500, 0), { left: 100, top: 50, width: 80, height: 150 });
  // The stack's own limits (WIN-20); the page's floor still holds.
  const limits = { minWidth: 150, maxWidth: 260, minHeight: 10, maxHeight: 170 };
  assert.deepEqual(resizedRect(c, "se", -100, 100, limits), { left: 100, top: 50, width: 150, height: 170 });
  assert.deepEqual(resizedRect(c, "w", -200, 0, limits), { left: 40, top: 50, width: 260, height: 150 });
  assert.deepEqual(resizedRect(c, "n", 0, 500, limits), { left: 100, top: 160, width: 200, height: 40 });
});

test("a graphic in polygon mode has its points to put handles on", () => {
  // EDM-12: in card coordinates.
  const part = (editmode) => ({
    ref: "graphic id 3 of stack id 1",
    kind: "graphic",
    props: { rect: "10,10,60,60", style: "polygon", points: "10,10\n60,10\n\n30,60", editmode },
  });
  const [shown] = describeView({ parts: [part("polygon")] }).parts;
  assert.deepEqual(shown.editPoints, { points: [[10, 10], [60, 10], [30, 60]], left: 10, top: 10 });
  assert.equal(describeView({ parts: [part("none")] }).parts[0].editPoints, undefined);
});

test("a graphic's path in polygon mode has handles and handlebars", () => {
  // GRC-6: as the engine places them; joined handles counted from 1.
  const part = (editmode) => ({
    ref: "graphic id 3 of stack id 1",
    kind: "graphic",
    pathBox: "0,0,100,10",
    pathHandles: "1,1,point,\n1,11,control,1\n101,11,control,4\n101,1,point,",
    props: { rect: "0,0,102,12", svgpath: "M0 0 C0 10 100 10 100 0", editmode },
  });
  const [shown] = describeView({ parts: [part("polygon")] }).parts;
  assert.deepEqual(shown.editPath.handles, [
    { at: [1, 1], control: false, joined: [] },
    { at: [1, 11], control: true, joined: [0] },
    { at: [101, 11], control: true, joined: [3] },
    { at: [101, 1], control: false, joined: [] },
  ]);
  assert.equal(describeView({ parts: [part("none")] }).parts[0].editPath, undefined);
  assert.deepEqual(parsePathHandles(""), []);
});

test("dashes, line ends, and joins reach every kind of graphic", () => {
  // GRC-31: a dashed box or oval is drawn as SVG, its line inside the rect.
  const shape = (props) =>
    describeView({ parts: [{ ref: "graphic id 3 of stack id 1", kind: "graphic", props: { rect: "10,10,50,30", linesize: "2", ...props } }] }).parts[0].shape;
  assert.equal(shape({ style: "rectangle", dashes: "" }), undefined);
  const box = shape({ style: "rectangle", dashes: "4,2", capstyle: "butt" });
  assert.deepEqual([box.style, box.dashes, box.cap, box.join], ["box", "4 2", "butt", "miter"]);
  assert.equal(shapePath(box), "M1,1H39V19H1Z");
  assert.equal(shapePath(shape({ style: "oval", dashes: "5" })), "M39,10A19,9 0 1 0 1,10A19,9 0 1 0 39,10Z");
  assert.equal(shapePath(shape({ style: "roundRect", dashes: "5", roundradius: "5" })).startsWith("M5,1H35A4,4 0 0 1 39,5V15"), true);
  const line = shape({ style: "polygon", points: "10,10\n50,30", joinstyle: "miter", miterlimit: "3", capstyle: "square" });
  assert.deepEqual([line.cap, line.join, line.miter, line.dashes], ["square", "miter", 3, ""]);
  assert.equal(shape({ style: "line", points: "10,10\n50,30" }).cap, "round");
});

test("a polygon's or curve's markers, but not while its points are edited", () => {
  // GRC-15, as observed in OXT-Beyond 2026-12-20: the borderColor fills a
  // marker and the hiliteColor outlines it.
  const shape = (props) =>
    describeView({
      parts: [{ ref: "graphic id 3 of stack id 1", kind: "graphic", colors: { bordercolor: "#FF0000", hilitecolor: "#0000FF" }, props: { rect: "10,10,50,30", style: "polygon", points: "10,10\n50,30", markerdrawn: true, markerpoints: "0,0\n0,3\n3,3\n\n5,5\n6,6", ...props } }],
    }).parts[0].shape;
  assert.deepEqual(shape({}).marker, { path: "M0,0L0,3L3,3M5,5L6,6", fill: "none", stroke: "#0000FF", width: 1 });
  assert.equal(shape({ markerfilled: true }).marker.fill, "#FF0000");
  assert.equal(shape({ markerlinesize: "0" }).marker.stroke, "none");
  for (const off of [{ markerdrawn: false }, { markerpoints: "" }, { editmode: "polygon" }, { style: "line" }]) assert.equal(shape(off).marker, undefined);
});

test("a graphic's SVG path fills its rect from the path's own box", () => {
  // GRC-3, GRC-5: whatever the style; the fill rule.
  const [shown] = describeView({
    parts: [
      {
        ref: "graphic id 3 of stack id 1",
        kind: "graphic",
        pathBox: "0,0,100,0",
        props: { rect: "10,10,60,60", style: "oval", svgpath: "M0 0 H100", fillrule: "evenodd", backcolor: "red" },
      },
    ],
  }).parts;
  assert.equal(shown.shape.style, "path");
  assert.equal(shown.shape.path, "M0 0 H100");
  assert.deepEqual(shown.shape.viewBox, [0, 0, 100, 1]);
  assert.equal(shown.shape.fillRule, "evenodd");
  assert.equal(shown.style.borderRadius, "");
  // Inside the rect less half the line (GRC-7).
  assert.equal(shown.shape.inset, 1);
  assert.deepEqual(shown.shape.box, { width: 48, height: 48 });
  assert.equal(shown.shape.keepRatio, false);
});

test("a path with no line is filled with its foreColor, and may keep its shape", () => {
  // GRC-8: an icon (WID-1).
  const icon = (more) =>
    describeView({
      parts: [
        {
          ref: "graphic id 3 of stack id 1",
          kind: "graphic",
          pathBox: "0,0,10,10",
          props: { rect: "0,0,40,20", svgpath: "M0 0 H10 V10 Z", linesize: "0", forecolor: "red", maintainaspectratio: "true", ...more },
        },
      ],
    }).parts[0].shape;
  assert.equal(icon({}).fill, "red");
  assert.equal(icon({}).stroke, "none");
  assert.equal(icon({}).keepRatio, true);
  assert.deepEqual(icon({}).box, { width: 40, height: 20 });
  assert.equal(icon({ backcolor: "blue" }).fill, "blue");
  // GRC-9: upside down, then turned.
  assert.equal(icon({}).flipped, false);
  assert.equal(icon({ flipped: "true", angle: "90" }).flipped, true);
  assert.equal(icon({ flipped: "true", angle: "90" }).angle, 90);
});

test("a scaled window is drawn larger and resizes in its stack's units", async () => {
  // WIN-32: the rect stays in the stack's units; the window and card are
  // drawn scaleFactor times as large from the card's top left.
  const view = { windows: { 1: { ref: "stack id 1", rect: "100,100,300,200", decorations: "", scaleFactor: "2", card: { ref: "card id 2" } } } };
  const [w] = describeWindows(view);
  assert.equal(w.scale, 2);
  assert.deepEqual([w.box.left, w.box.top, w.box.width, w.box.height], [100, 100, 400, 200]);
  assert.deepEqual([w.card.width, w.card.height, w.card.scale], [200, 100, 2]);
  // Empty, 0, or nonsense draws at 1.
  for (const scaleFactor of ["", "0", "abc"]) {
    const [plain] = describeWindows({ windows: { 1: { ...view.windows[1], scaleFactor } } });
    assert.equal(plain.scale, 1);
    assert.equal(plain.card.scale, undefined);
  }
  // Dragging 20 page pixels at 2 is 10 of the stack's; a left edge moves
  // on the page by what the width lost, drawn at 2.
  const c = { left: 100, top: 50, width: 200, height: 150 };
  assert.deepEqual(resizedRect(c, "se", 20, 40, {}, 2), { left: 100, top: 50, width: 210, height: 170 });
  assert.deepEqual(resizedRect(c, "w", 60, 0, {}, 2), { left: 160, top: 50, width: 170, height: 150 });
});

test("a card with its own scale is zoomed inside a window of the same size", async () => {
  // WIN-33: the window keeps the stack's size (times the stack's scale);
  // the card is drawn at both scales in a viewport that size.
  const win = (stackScale, cardScale) => ({ windows: { 1: { ref: "stack id 1", rect: "0,0,200,100", decorations: "", scaleFactor: stackScale, card: { ref: "card id 2", props: { scalefactor: cardScale } } } } });
  const [w] = describeWindows(win("1", "2"));
  assert.deepEqual([w.box.width, w.box.height], [200, 100]);
  assert.equal(w.card.scale, 2);
  assert.deepEqual(w.card.viewport, { width: 200, height: 100 });
  const [both] = describeWindows(win("2", "1.5"));
  assert.deepEqual([both.box.width, both.box.height], [400, 200]);
  assert.equal(both.card.scale, 3);
  assert.deepEqual(both.card.viewport, { width: 400, height: 200 });
  // At 1 there is no viewport, and nothing changes.
  const [plain] = describeWindows(win("1", "1"));
  assert.equal(plain.card.scale, undefined);
  assert.equal(plain.card.viewport, undefined);
});

test("a list field is drawn as rows, the chosen ones hilited, and a press chooses lines (LFD-1, LFD-4)", async () => {
  const { e, out } = await engineWith(`
create field "L"
put "a" & return & "b" & return & "c" into field "L"
set the lockText of field "L" to true
set the listBehavior of field "L" to true
set the hilitedLine of field "L" to 2
set the script of field "L" to "on selectionChanged" & return & "put the selectedText of me" & return & "end selectionChanged"
create field "Plain"
`);
  let parts = describeView(e.view()).parts;
  const list = parts.find((p) => p.name === "L");
  assert.equal(list.tag, "div");
  assert.deepEqual(list.list, [
    { text: "a", hilited: false },
    { text: "b", hilited: true },
    { text: "c", hilited: false },
  ]);
  assert.equal(parts.find((p) => p.name === "Plain").list, undefined);
  // A press on line 3 chooses it and runs selectionChanged; below the lines,
  // the list keeps its choice but still takes the press (for mouseRelease).
  const handlers = { message: (t) => out.push(t) };
  assert.equal(await e.listClick(list.ref, 3, false, false, handlers), true);
  assert.equal(await e.listClick(list.ref, 0, false, false, handlers), true);
  assert.deepEqual(out, ["c"]);
  parts = describeView(e.view()).parts;
  assert.deepEqual(parts.find((p) => p.name === "L").list.map((l) => l.hilited), [false, false, true]);
  // Not a list field: left to the page.
  assert.equal(await e.listClick(parts.find((p) => p.name === "Plain").ref, 1, false, false, handlers), false);
});

test("tab stops make columns, the last one's width repeating (TBL-1)", () => {
  assert.deepEqual(tabStops("20,100,30"), [20, 100, 130]);
  assert.deepEqual(tabStops(""), []);
  assert.deepEqual(tabColumns([50], 160), [
    { left: 0, width: 50 },
    { left: 50, width: 50 },
    { left: 100, width: 50 },
    { left: 150, width: 50 },
  ]);
  assert.deepEqual(
    tabColumns([20, 100, 130], 150).map((c) => c.left),
    [0, 20, 100, 130],
  );
});

test("a locked table is drawn as rows of cells, with grid lines and a header (TBL-1, TBL-2, TBL-5)", async () => {
  const { e } = await engineWith(`
create field "T"
set the rect of field "T" to 0,0,200,100
put "a" & tab & "b" & return & "c" & tab & "d" into field "T"
set the style of field "T" to "table"
set the lockText of field "T" to true
set the tabStops of field "T" to 100
set the tabAlign of field "T" to "left,right"
set the colNames of field "T" to "Name" & return & "Size"
set the textHeight of field "T" to 22
create field "Open"
set the tabStops of field "Open" to 40
create pickList "P"
`);
  const parts = describeView(e.view()).parts;
  const t = parts.find((p) => p.name === "T");
  assert.equal(t.tag, "div");
  assert.equal(t.rows.isList, false);
  assert.deepEqual(t.rows.columns, [
    { left: 0, width: 100 },
    { left: 100, width: 100 },
  ]);
  assert.deepEqual(t.rows.align.slice(0, 2), ["left", "right"]);
  assert.equal(t.rows.hGrid, true);
  assert.deepEqual(t.rows.header, ["Name", "Size"]);
  assert.equal(t.style.lineHeight, "22px");
  // Unlocked: still a textarea, its tabs at the first stop.
  const open = parts.find((p) => p.name === "Open");
  assert.equal(open.tag, "textarea");
  assert.equal(open.style.tabSize, "40px");
  // MediaTalk's pickList: a locked table whose rows are chosen.
  assert.equal(parts.find((p) => p.name === "P").rows.isList, true);
});

test("an unlocked table is drawn as cells to edit, with a row to type in when empty (TBL-9)", async () => {
  const { e } = await engineWith(`
create field "T"
set the rect of field "T" to 0,0,200,100
set the style of field "T" to "table"
put "a" & tab & "b" & softReturn & "c" into field "T"
create dataSheet "D"
`);
  const parts = describeView(e.view()).parts;
  const t = parts.find((p) => p.name === "T");
  assert.equal(t.tag, "div");
  assert.equal(t.rows.editable, true);
  assert.equal(t.rows.isList, false);
  assert.deepEqual(t.list.map((l) => l.text), ["a\tb\vc"]);
  // MediaTalk's dataSheet: an editable table, one empty row to start.
  const sheet = parts.find((p) => p.name === "D");
  assert.equal(sheet.rows.editable, true);
  assert.deepEqual(sheet.list.map((l) => l.text), [""]);
});

test("a part's effects become one SVG filter, layered and placed as OXT draws them", () => {
  // FX-4.
  assert.equal(effectsFilter({}, { width: 10, height: 10 }), null);
  const fx = effectsFilter(
    {
      dropshadow: { color: "255,0,0", opacity: "255", size: "0", distance: "10", angle: "90", knockout: "false" },
      coloroverlay: { color: "0,255,0", opacity: "128", blendmode: "multiply" },
      innerglow: { size: "4", spread: "255" },
    },
    { width: 100, height: 50 },
  );
  const steps = (tag) => fx.steps.filter(([t]) => t === tag).map(([, a]) => a);
  assert.deepEqual(steps("feOffset").map((a) => [a.dx, a.dy]), [["0", "10"]], "90 degrees is straight down");
  assert.ok(!steps("feComposite").some((a) => a.in === "drop" && a.operator === "out"), "knockout false keeps it under");
  assert.ok(steps("feFlood").some((a) => a["flood-color"] === "rgb(0,255,0)" && a["flood-opacity"] === String(128 / 255)));
  assert.ok(steps("feBlend").some((a) => a.mode === "multiply"));
  assert.ok(steps("feComponentTransfer").some((a) => a.children?.[0]?.[1]?.slope === "255"), "a full spread is solid");
  const merged = steps("feMerge")[0].children.map(([, a]) => a.in);
  assert.deepEqual(merged, ["drop", "glow-on"], "the shadow under, the part with its overlay and glow over");
  assert.ok(fx.x < 0 && fx.height > 1, "room for the shadow");
});

test("a gradient's types, repeats and ends follow OXT's snapshots", () => {
  // GRD-5: OXT-Beyond 2026-12-17, a red to blue ramp from 50,50 to 100,50
  // via 50,100 in a 100 by 100 box: the red of each sampled pixel.
  const g = { ramp: "0.00000,255,0,0\n1.00000,0,0,255", from: "50,50", to: "100,50", via: "50,100" };
  const red = (extra, x, y) => gradientPixels({ ...g, ...extra }, { left: 0, top: 0, width: 100, height: 100 }).data[(y * 100 + x) * 4];
  const near = (got, want, what) => assert.ok(Math.abs(got - want) <= 4, `${what}: ${got}, OXT ${want}`);
  const samples = {
    linear: [[75, 50, 125], [90, 60, 48], [30, 50, 255]],
    radial: [[75, 75, 72], [40, 60, 183], [10, 10, 0]],
    conical: [[50, 75, 193], [30, 50, 129], [60, 40, 30]],
    diamond: [[75, 75, 126], [90, 60, 49], [10, 10, 54]],
    spiral: [[50, 75, 189], [30, 50, 27], [60, 40, 153]],
    xy: [[75, 75, 189], [90, 60, 212], [10, 10, 96]],
    sqrtxy: [[75, 50, 238], [75, 75, 126], [90, 60, 151]],
  };
  for (const [type, points] of Object.entries(samples)) {
    for (const [x, y, want] of points) near(red({ type }, x, y), want, `${type} at ${x},${y}`);
  }
  for (const [x, want] of [[60, 148], [75, 250], [85, 148], [99, 5]]) near(red({ repeat: "2" }, x, 50), want, `repeat 2 at ${x}`);
  for (const [x, want] of [[60, 148], [75, 5], [85, 107], [99, 250]]) near(red({ repeat: "2", mirror: "true" }, x, 50), want, `mirror at ${x}`);
  for (const [x, want] of [[10, 202], [30, 99], [49, 2]]) near(red({ wrap: "true" }, x, 50), want, `wrap at ${x}`);
  assert.equal(gradientAt("conical", 0, 1), 0.25, "a quarter turn clockwise, y down");
});

test("the blendLevel and the ink of a part", () => {
  // PRT-19
  assert.deepEqual(blending({ ink: "srcCopy", blendlevel: "0" }), {});
  assert.deepEqual(blending({ ink: "blendMultiply", blendlevel: "40" }), { opacity: 0.6, mix: "multiply" });
  assert.deepEqual(blending({ ink: "noop" }), { opacity: 0 });
  assert.deepEqual(blending({ ink: "reverse" }), { mix: "difference", recolor: "brightness(0) invert(1)" });
  assert.deepEqual(blending({ ink: "srcOr" }), {});
});

test("patterns take the place of colors", () => {
  // PAT-3: a button's, a graphic's fill and line, and a card's.
  const tile = { src: "data:,x", width: "8", height: "4" };
  const css = 'url("data:,x") 0 0 / 8px 4px repeat border-box';
  const colors = { forecolor: "#000000", backcolor: "#FFFFFF", hilitecolor: "#0000FF", bordercolor: "#000000" };
  const props = { rect: "0,0,40,40", visible: "true", enabled: "true" };
  const drawn = describeView({
    stack: { props: { rect: "0,0,100,100" } },
    card: { ref: "c", colors, props: {}, patterns: { backpattern: tile } },
    parts: {
      1: { ref: "b", kind: "button", colors, patterns: { backpattern: tile }, props },
      2: { ref: "t", kind: "button", colors, patterns: { backpattern: tile }, props: { ...props, style: "transparent" } },
      3: { ref: "g", kind: "graphic", colors, patterns: { backpattern: tile, forepattern: tile }, props: { ...props, style: "rectangle" } },
      4: { ref: "h", kind: "graphic", colors, patterns: { backpattern: tile }, props: { ...props, style: "rectangle", backpattern: "1001" } },
    },
  });
  assert.equal(drawn.card.pattern, tile);
  const [button, clear, lined, filled] = drawn.parts;
  assert.equal(button.style.background, css);
  // One that only inherits it is still see-through.
  assert.equal(clear.style.background, "transparent");
  assert.deepEqual(lined.shape.tiles, { fill: null, stroke: tile });
  assert.equal(filled.style.background, css);
});

test("edges are drawn on controls that ask for them", () => {
  // PRT-20, PAT-6: as observed in OXT-Beyond (2026-12-20).
  const tile = { src: "data:image/png;base64,AA==", width: "8", height: "8" };
  const colors = { forecolor: "#000000", backcolor: "#FFFFFF", bordercolor: "#00FF00", topcolor: "#FF0000", bottomcolor: "#0000FF", shadowcolor: "#00FFFF" };
  const props = { rect: "0,0,60,40", visible: "true", enabled: "true", showborder: "true", threed: "true", borderwidth: "2" };
  const of = (kind, more = {}, patterns = undefined) =>
    describeView({
      stack: { props: { rect: "0,0,100,100" } },
      card: { ref: "c", colors, props: {} },
      parts: { 1: { ref: "p", kind, colors, patterns, props: { ...props, ...more } } },
    }).parts[0];
  const [up, down] = ["#FF0000 #0000FF #0000FF #FF0000", "#0000FF #FF0000 #FF0000 #0000FF"];
  // Nobody changed these: this page's own look.
  assert.equal(of("button").style.borderWidth, undefined);
  assert.equal(of("field").style.borderWidth, undefined);
  // A button stands out, a field and a group are pushed in.
  assert.equal(of("button", { borderwidth: "4" }).style.borderColor, up);
  assert.equal(of("button", { topcolor: "red", hilite: "true" }).style.borderColor, down);
  assert.equal(of("field", { topcolor: "red" }).style.borderColor, down);
  assert.equal(of("group", { bottomcolor: "blue" }).style.borderColor, down);
  assert.equal(of("field", { threed: "false", borderwidth: "5" }).style.borderWidth, "5px");
  // None without a border, nor where a button has a shape of its own.
  assert.equal(of("button", { topcolor: "red", showborder: "false" }).bevel, undefined);
  assert.equal(of("button", { topcolor: "red", style: "roundRect" }).bevel, undefined);
  // Patterns.
  const raised = of("button", {}, { toppattern: tile });
  assert.ok(raised.framed && raised.vars["--xt-frame"].endsWith("0 fill / 0 / 0px 0px 0px 0px stretch"));
  assert.ok(!of("button", {}, { borderpattern: tile }).framed, "a bevel has no borderPattern");
  assert.ok(of("field", { threed: "false" }, { borderpattern: tile }).framed);
  const cast = of("field", { shadow: "true" }, { shadowpattern: tile });
  assert.equal(cast.style.boxShadow, undefined);
  assert.ok(cast.vars["--xt-frame"].endsWith("/ 0px 4px 4px 0px stretch"));
  assert.equal(of("field", {}, { shadowpattern: tile }).framed, undefined);
  const ring = of("field", {}, { focuspattern: tile });
  assert.equal(ring.vars["--xt-frame"], "none");
  assert.ok(ring.vars["--xt-frame-focus"].endsWith("/ 2px 2px 2px 2px stretch"));
  assert.equal(of("field", { traversalon: "false" }, { focuspattern: tile }).framed, undefined);
  assert.ok(of("graphic").edgePicture && !of("graphic", { showborder: "false" }).edgePicture);
  // PRT-24: an image stands out whenever it shows its border; it doesn't
  // by default. A scrollbar has none.
  assert.equal(of("image", { borderwidth: "4" }).style.borderColor, up);
  assert.equal(of("image", { borderwidth: "4" }).style.borderWidth, "4px");
  assert.equal(of("image", { threed: "false" }).style.borderColor, "#00FF00 #00FF00 #00FF00 #00FF00");
  assert.equal(of("image", { showborder: undefined }).style.borderWidth, undefined);
  assert.equal(of("scrollbar").style.borderColor, undefined);
});

test("cursors as CSS", () => {
  // CUR-2, CUR-3
  assert.equal(cursorCss(undefined), "");
  assert.equal(cursorCss("ibeam"), "text");
  assert.equal(cursorCss({ src: "data:,x", hotSpot: "9,1" }), 'url("data:,x") 8 0, auto');
});

test("a disabled control is drawn at half its strength", () => {
  // DIS-1; with a blendLevel, half of what that leaves.
  assert.equal(partOpacity({ enabled: true }), 1);
  assert.equal(partOpacity({ enabled: false }), 0.5);
  assert.equal(partOpacity({ enabled: false, opacity: 0.6 }), 0.3);
});

test("the browse hand shows on the development page only, and tool icons are cursors", () => {
  // TL-15: a stand-in document, enough for showCursor.
  const fake = () => {
    const classes = new Set();
    const vars = new Map();
    return {
      documentElement: {
        classList: { toggle: (n, on) => (on ? classes.add(n) : classes.delete(n)), has: (n) => classes.has(n) },
        style: { getPropertyValue: (n) => vars.get(n) ?? "", setProperty: (n, v) => vars.set(n, v) },
      },
      vars,
      // PNT-24 listens for Caps Lock on the document.
      addEventListener: () => {},
    };
  };
  const ide = fake();
  showCursor(ide, { toolCursor: "browse" }, true);
  assert.ok(ide.documentElement.classList.has("xt-browse-cursor"));
  assert.match(ide.vars.get("--xt-browse-cursor"), /^url\("data:image\/svg\+xml,.*"\) \d+ \d+, pointer$/);
  const standalone = fake();
  showCursor(standalone, { toolCursor: "browse" }, false);
  assert.ok(!standalone.documentElement.classList.has("xt-browse-cursor"));
  assert.ok(!standalone.documentElement.classList.has("xt-tool-cursor"));
  for (const name of ["spray", "bucket"]) assert.match(cursorCss(name), /^url\("data:image\/svg\+xml,.*"\) \d+ \d+, crosshair$/, name);
});

test("the pen tool's path: lines between corners, curves at smooth points", () => {
  // PEN-1
  assert.equal(penPath([{ p: [0, 0] }, { p: [10, 0] }]), "M0,0 L10,0");
  assert.equal(penPath([{ p: [0, 0] }, { p: [10, 0], in: [5, -5], out: [15, 5] }, { p: [10, 10] }], true), "M0,0 C0,0 5,-5 10,0 C15,5 10,10 10,10 L0,0 Z");
  assert.equal(penPath([{ p: [0, 0] }], false, [3, 4]), "M0,0 L3,4");
});

test("a player's scrubber spans a file's length, or what a live stream still holds", () => {
  // PLY-8
  const ranges = (...pairs) => ({ length: pairs.length, start: (i) => pairs[i][0], end: (i) => pairs[i][1] });
  assert.deepEqual(mediaSpan({ duration: 12, seekable: ranges([0, 12]) }), { from: 0, to: 12, live: false });
  assert.deepEqual(mediaSpan({ duration: Infinity, seekable: ranges([30, 90]), currentTime: 80 }), { from: 30, to: 90, live: true });
  assert.deepEqual(mediaSpan({ duration: Infinity, seekable: ranges(), currentTime: 5 }), { from: 5, to: 5, live: true });
  assert.equal(mediaSpan({ duration: NaN, seekable: ranges() }), null);
});

test("a webVideo knows YouTube's, Vimeo's, and Dailymotion's pages, and their embedded players", () => {
  // PLY-9: offline; nothing is loaded.
  const yt = "https://www.youtube-nocookie.com/embed/aqz-KE-bpKQ?enablejsapi=1&playsinline=1&rel=0";
  for (const page of [
    "https://www.youtube.com/watch?v=aqz-KE-bpKQ&t=30s",
    "https://youtu.be/aqz-KE-bpKQ?si=x",
    "https://m.youtube.com/watch?v=aqz-KE-bpKQ",
    "https://www.youtube.com/embed/aqz-KE-bpKQ",
    "https://www.youtube.com/shorts/aqz-KE-bpKQ",
    "https://www.youtube.com/live/aqz-KE-bpKQ",
  ]) {
    assert.equal(videoSite(page)?.embed, yt, page);
  }
  assert.equal(videoSite("https://youtu.be/aqz-KE-bpKQ", "http://127.0.0.1:8000").embed, `${yt}&origin=http%3A%2F%2F127.0.0.1%3A8000`);
  // A page from disk has no origin to give.
  assert.equal(videoSite("https://youtu.be/aqz-KE-bpKQ", "null").embed, yt);
  assert.equal(videoSite("https://vimeo.com/76979871").embed, "https://player.vimeo.com/video/76979871?api=1");
  assert.equal(videoSite("https://vimeo.com/channels/staffpicks/76979871").id, "76979871");
  assert.equal(videoSite("https://player.vimeo.com/video/76979871?h=abc123").embed, "https://player.vimeo.com/video/76979871?api=1&h=abc123");
  assert.equal(videoSite("https://vimeo.com/76979871/abc123").embed, "https://player.vimeo.com/video/76979871?api=1&h=abc123");
  assert.equal(videoSite("https://www.dailymotion.com/video/x7tgad0_some-title").embed, "https://www.dailymotion.com/embed/video/x7tgad0?api=postMessage");
  assert.equal(videoSite("https://dai.ly/x7tgad0").id, "x7tgad0");
  for (const other of ["", "song.mp3", "file:///a.mp4", "https://example.com/watch?v=aqz-KE-bpKQ", "https://www.youtube.com/watch?v=short", "https://vimeo.com/about", "ftp://youtu.be/aqz-KE-bpKQ"]) {
    assert.equal(videoSite(other), null, other);
  }
});

test("a webVideo reads each site's messages and writes its commands", () => {
  // PLY-9
  assert.deepEqual(siteEvent("youtube", JSON.stringify({ event: "onReady" })), { ready: true });
  assert.deepEqual(siteEvent("youtube", JSON.stringify({ event: "infoDelivery", info: { playerState: 1, currentTime: 2.5, duration: 60 } })), { state: "playing", time: 2.5, duration: 60 });
  assert.deepEqual(siteEvent("youtube", JSON.stringify({ event: "onStateChange", info: 0 })), { state: "ended" });
  assert.deepEqual(siteEvent("vimeo", { event: "timeupdate", data: { seconds: 3, duration: 90 } }), { time: 3, duration: 90 });
  assert.deepEqual(siteEvent("vimeo", JSON.stringify({ event: "pause", data: { seconds: 4 } })), { state: "paused", time: 4 });
  assert.deepEqual(siteEvent("vimeo", JSON.stringify({ method: "getDuration", value: 90 })), { duration: 90 });
  assert.deepEqual(siteEvent("dailymotion", "event=apiready&id=p"), { ready: true });
  assert.deepEqual(siteEvent("dailymotion", "event=timeupdate&time=12.5"), { time: 12.5 });
  assert.deepEqual(siteEvent("dailymotion", "event=end"), { state: "ended" });
  assert.equal(siteEvent("youtube", "not json"), null);
  assert.equal(siteEvent("vimeo", 42), null);

  assert.deepEqual(JSON.parse(siteCommand("youtube", "seek", 12)), { event: "command", func: "seekTo", args: [12, true], id: 1, channel: "widget" });
  assert.deepEqual(JSON.parse(siteCommand("youtube", "volume", 0.5)).args, [50]);
  assert.deepEqual(JSON.parse(siteCommand("vimeo", "play")), { method: "play" });
  assert.deepEqual(JSON.parse(siteCommand("vimeo", "seek", 3)), { method: "setCurrentTime", value: 3 });
  assert.equal(siteCommand("vimeo", "listen").length, 5);
  assert.deepEqual(JSON.parse(siteCommand("dailymotion", "seek", 3)), { command: "seek", parameters: [3] });
  assert.equal(siteCommand("dailymotion", "rate", 2), null);
});
