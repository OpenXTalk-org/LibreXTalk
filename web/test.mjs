// Tests of the browser host's logic in Node.js, with the real WebAssembly
// engine and a fake page that plays the person. Build the engine first:
//
//   cargo build -p xt-wasm --profile wasm-release --target wasm32-unknown-unknown
//   node --test web/test.mjs

import { testFont } from "./test-font.mjs";
import { tourFont } from "../tools/tour-font.mjs";
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { XtEngine } from "../crates/xt-wasm/js/xt.mjs";
import { BrowserHost, EFFECTS } from "./host.mjs";
import { StackLibrary } from "./library.mjs";
import { APART_FROM, PictureUrls } from "./picture-urls.mjs";
import { acceptFor, playableWav, wavSamples } from "./ui.mjs";
import { fontStack, setPseudoFonts } from "./fonts.mjs";
import { linkedUrl, NativeApp, systemMenus } from "./native.mjs";
import { databaseText } from "../tools/database.mjs";
import { BankMusic, PageMusic, readMidi, usesInstruments, usesSoundBanks } from "./music.mjs";
import { PageMidi } from "./midi.mjs";
import { PageRecorder, wavFile } from "./recording.mjs";
import { PageSpeech } from "./speech.mjs";
import { describeWindows, findShortcut } from "./backend.mjs";
import { withoutNativeFrame } from "./screen.mjs";

const wasmBytes = await readFile(
  process.env.XT_WASM ??
    fileURLToPath(
      new URL("../target/wasm32-unknown-unknown/wasm-release/xt_wasm.wasm", import.meta.url),
    ),
);

/** A page that answers from a script of replies and records what it saw. */
class FakeUi {
  constructor(replies = {}) {
    this.replies = replies;
    this.seen = [];
    this.out = [];
  }
  message(text) {
    this.out.push(text);
  }
  // SND-2: remembers each sound; `end()` ends the one playing.
  play(sound, done) {
    this.seen.push(["play", sound.name, sound.type, sound.looping, sound.data.length]);
    this.playing = done;
  }
  stopSound() {
    this.seen.push(["stop"]);
  }
  async answer(prompt, buttons) {
    this.seen.push(["answer", prompt, buttons]);
    return this.replies.answer ?? 0;
  }
  // PCK-1: { button, lines }, the button counted from 0.
  async pick(prompt, items, buttons, multiple) {
    this.seen.push(["pick", prompt, items, buttons, multiple]);
    return this.replies.pick ?? null;
  }
  async ask(prompt, initial) {
    this.seen.push(["ask", prompt, initial]);
    return "ask" in this.replies ? this.replies.ask : initial;
  }
  async pickFile(prompt, types) {
    this.seen.push(["pickFile", prompt, types]);
    return this.replies.file ?? null;
  }
  async color(prompt, initial) {
    this.seen.push(["color", prompt, initial]);
    return this.replies.color ?? null;
  }
  async choose(prompt, options) {
    this.seen.push(["choose", prompt, options]);
    return this.replies.choose ?? null;
  }
  async notice(text) {
    this.seen.push(["notice", text]);
  }
}

/** Fake localStorage. */
class FakeStorage {
  map = new Map();
  get length() {
    return this.map.size;
  }
  key(i) {
    return [...this.map.keys()][i] ?? null;
  }
  getItem(k) {
    return this.map.has(k) ? this.map.get(k) : null;
  }
  setItem(k, v) {
    this.map.set(k, String(v));
  }
  removeItem(k) {
    this.map.delete(k);
  }
}

async function host(replies, library = new StackLibrary(new FakeStorage())) {
  const ui = new FakeUi(replies);
  const engine = await XtEngine.instantiate(wasmBytes);
  return { h: new BrowserHost(engine, ui, library), ui, library };
}

test("a script's quit ends a native app as the person's Quit does, and says so in a page (QIT-2)", async () => {
  const { h, ui } = await host({});
  let asked = 0;
  h.native = { inStore: (path) => path, onQuitAsked: () => asked++ };
  await h.run('put "before"\nquit\nput "after"');
  assert.equal(asked, 1);
  assert.deepEqual(ui.out, ["before"]);
});

test("a script's quit in a web page asks whether to reload it (QIT-3)", async () => {
  for (const [answer, reloads] of [[1, 1], [0, 0]]) {
    const { h, ui } = await host({ answer });
    let loaded = 0;
    ui.reload = () => loaded++;
    await h.run('quit\nput "after"');
    await new Promise((done) => setTimeout(done, 5));
    assert.deepEqual(ui.seen, [["answer", "The stack has quit. Reload the page to start again?", ["Not Now", "Reload"]]]);
    assert.equal(loaded, reloads);
    assert.deepEqual(ui.out, []);
  }
});

test("answer and ask go to the page's dialogs", async () => {
  const { h, ui } = await host({ answer: 1, ask: "Ada" });
  await h.run('answer "Sure?" with "Yes" or "No"\nput it\nask "Name?" with "x"\nput it');
  assert.deepEqual(ui.out, ["No", "Ada"]);
  assert.deepEqual(ui.seen, [
    ["answer", "Sure?", ["Yes", "No"]],
    ["ask", "Name?", "x"],
  ]);
});

test("the pseudoFonts reach the page, which draws a use in its fonts (FNT-5)", async () => {
  const { h } = await host({});
  assert.equal(h.view().pseudoFonts, undefined, "none until set");
  await h.run('set the pseudoFonts["Menu"] to "Lucida Grande,Helvetica Neue"\ncreate button "B"\nset the textFont of button "B" to "(Menu)"');
  const view = h.view();
  assert.deepEqual({ ...view.pseudoFonts }, { Menu: "Lucida Grande,Helvetica Neue" });
  setPseudoFonts(view.pseudoFonts);
  assert.match(fontStack("(Menu)"), /^"Lucida Grande", "Helvetica Neue", system-ui/);
  setPseudoFonts({});
});

test("a cancelled ask empties it and sets the result", async () => {
  const { h, ui } = await host({ ask: null });
  await h.run('ask "Name?"\nput "[" & it & "] " & the result');
  assert.deepEqual(ui.out, ["[] Cancel"]);
});

test("answer file returns the picked file's name, which open stack can use", async () => {
  // A stack saved by one engine, picked as a file by the person in another.
  const first = await host({});
  await first.h.run('create stack "Picked"\nsave this stack as "p.xtstack.html"');
  const text = first.library.open("p.xtstack.html");

  const { h, ui } = await host({ file: { name: "from-disk.xtstack.html", text } });
  await h.run(
    'answer file "Open which stack?" of type "html"\nput it\nopen stack it\nput the short name of this stack',
  );
  assert.deepEqual(ui.out, ["from-disk.xtstack.html", "Picked"]);
  assert.deepEqual(ui.seen[0], ["pickFile", "Open which stack?", ["html"]]);
});

test("a cancelled file pick cancels", async () => {
  const { h, ui } = await host({});
  await h.run('answer file "Open:"\nput the result');
  assert.deepEqual(ui.out, ["Cancel"]);
});

test("the other dialog forms", async () => {
  const { h, ui } = await host({ color: "#336699", choose: "dissolve", ask: "notes.txt" });
  await h.run(
    [
      'answer color with "#ff0000"',
      "put it",
      "answer effect",
      "put it",
      'ask file "Save as:" with "a.txt"',
      "put it",
    ].join("\n"),
  );
  assert.deepEqual(ui.out, ["#336699", "dissolve", "notes.txt"]);
  assert.deepEqual(ui.seen[1], ["choose", "Choose a visual effect:", EFFECTS]);
});

test("a page can't choose a program, so answer program cancels (DLG-10)", async () => {
  const { h, ui } = await host({});
  await h.run('answer program "Which?"\nput "[" & it & "]" && the result');
  assert.deepEqual(ui.out, ["[] Cancel"]);
  assert.equal(ui.seen[0][0], "notice");
});

test("saved stacks are kept in the browser's storage and open again", async () => {
  const storage = new FakeStorage();
  const first = await host({}, new StackLibrary(storage));
  await first.h.run(
    'create stack "Kept"\ncreate button "B"\nsave this stack as "kept.xtstack.html"',
  );
  assert.deepEqual(first.library.savedNames(), ["kept.xtstack.html"]);

  // A reload: a new engine and a new library over the same storage.
  const { h, ui } = await host({}, new StackLibrary(storage));
  await h.run('open stack "kept.xtstack.html"\nput the short name of this stack\nput the number of buttons');
  assert.deepEqual(ui.out, ["Kept", "1"]);
});

test("a stack saved in OpenXTalk's format is kept and opens again (OXT-20)", async () => {
  const storage = new FakeStorage();
  const first = await host({}, new StackLibrary(storage));
  await first.h.run(
    'create stack "Oxt"\ncreate button "B"\nset the cNote of button "B" to "hi"\nsave this stack as "oxt.oxtstack"\nput the result & "|"',
  );
  assert.deepEqual(first.ui.out, ["|"]);
  // The bytes are OpenXTalk's 8100 format, not text.
  const bytes = first.library.openBytes("oxt.oxtstack");
  assert.equal(new TextDecoder().decode(bytes.slice(0, 8)), "REVO8100");
  // A reload: a new engine and a new library over the same storage.
  const { h, ui } = await host({}, new StackLibrary(storage));
  await h.run('open stack "oxt.oxtstack"\nput the short name of this stack && the cNote of button "B"');
  assert.deepEqual(ui.out, ["Oxt hi"]);
});

test("files in the IDE's folders are kept between visits; others are not", async () => {
  // IDE-2: /preferences and /support are kept in the browser's storage.
  const storage = new FakeStorage();
  const first = await host({}, new StackLibrary(storage));
  await first.h.run(
    'create folder "/preferences/libreXTalk"\ncreate folder "/support/libreXTalk"\nput "one" & numToChar(233) into url "file:/preferences/libreXTalk/Note.txt"\nput "two" into url "file:/support/libreXTalk/Cache.txt"\nput "gone" into url "file:loose.txt"',
  );
  // A reload: a new engine and a new library over the same storage.
  const { h, ui } = await host({}, new StackLibrary(storage));
  await h.run(
    'put url "file:/preferences/libreXTalk/Note.txt"\nput url "file:/support/libreXTalk/Cache.txt"\nget url "file:loose.txt"\nif the result is "can\'t open file" then put "no loose"',
  );
  assert.deepEqual(ui.out, ["oneé", "two", "no loose"]);
});

test("opening an unknown stack is an error a script can catch", async () => {
  const { h, ui } = await host({});
  await h.run('try\n  open stack "nope.xtstack.html"\ncatch e\n  put e\nend try');
  assert.match(ui.out[0], /No stack file named "nope.xtstack.html"/);
});

test("a library without storage keeps stacks in memory", () => {
  const library = new StackLibrary(null);
  library.save("a", "text a");
  assert.equal(library.open("a"), "text a");
  assert.deepEqual(library.savedNames(), ["a"]);
  library.remove("a");
  assert.throws(() => library.open("a"), /No stack file/);
});

test("storage that refuses to save is reported", () => {
  const full = new FakeStorage();
  full.setItem = () => {
    throw new Error("quota exceeded");
  };
  assert.throws(() => new StackLibrary(full).save("a", "x"), /would not store "a": quota exceeded/);
});

test("file types become a file input's accept list", () => {
  assert.equal(acceptFor(["txt", ".md", "HTML"]), ".txt,.md,.html");
  // Classic Mac file types become the extensions a browser knows.
  assert.equal(acceptFor(["TEXT", "PICT"]), ".txt,.pict,.pct");
  // A HyperCard stack has no extension: no filter.
  assert.equal(acceptFor(["STAK"]), "");
  assert.equal(acceptFor([]), "");
});

test("the Tour opens from its stack file, with its handlers in its own scripts", async () => {
  const tour = await readFile(fileURLToPath(new URL("./tour.xtstack.html", import.meta.url)), "utf8");
  const { h, ui, library } = await host({});
  library.addPicked("tour.xtstack.html", tour);
  await h.run(`open stack "tour.xtstack.html"
put the short name of this stack && the number of cards
go card "Parts"
send "mouseUp" to button "plus" of Counter "Apples"
send "mouseUp" to button "plus" of Counter "Apples"
put field "display" of Counter "Apples"
send "mouseUp" to button "Next"
put the short name of this card
lookDark
put the stackAppearance of this stack`);
  assert.deepEqual(ui.out, ["Tour 30", "2", "Windows", "dark"]);
});

test("the Tour's cards are in groups, and its Welcome card links to them in that order", async () => {
  // Maintainer, 2026-12-27: cards about the same thing are together.
  const tour = await readFile(fileURLToPath(new URL("./tour.xtstack.html", import.meta.url)), "utf8");
  const cards = [...tour.matchAll(/<xt-card id="\d+"[^>]* name="([^"]+)"/g)].map((m) => m[1]);
  assert.deepEqual(cards, [
    "Welcome",
    "Styled text", "Fonts", "Lists and lines", "Fields",
    "Choosing and finding", "Buttons", "Parts",
    "Windows", "Screen and paper",
    "Colors", "Gradients", "Effects", "Pictures", "Cursors", "Image tools", "Painting", "Brushes", "Paths", "Editing", "Motion",
    "Music", "Speech", "Web",
    "JSON, XML, databases", "Lists and dictionaries", "Tables", "Data grids",
    "More", "Try the language",
  ]);
  const intro = tour.slice(tour.indexOf('name="Intro"'), tour.indexOf("</xt-field>", tour.indexOf('name="Intro"')));
  assert.deepEqual([...intro.matchAll(/href="([^"]+)"/g)].map((m) => m[1]), cards.slice(1));
});

test("no part on a Tour card covers the background's Back or Next button", async () => {
  // Reported by the maintainer 2026-12-24: two demo buttons sat over Back.
  const tour = await readFile(fileURLToPath(new URL("./tour.xtstack.html", import.meta.url)), "utf8");
  const rectOf = (tag) => tag.match(/ rect="(-?\d+),(-?\d+),(-?\d+),(-?\d+)"/)?.slice(1).map(Number);
  const nav = ["Back", "Next"].map((name) => rectOf(tour.match(new RegExp(`<xt-button id="\\d+" name="${name}"[^>]*>`))[0]));
  const [, cards] = tour.split(/(?=<xt-card )/).reduce(([seen, list], chunk) => [true, seen ? [...list, chunk] : list], [false, []]);
  for (const card of cards) {
    const cardName = card.match(/name="([^"]*)"/)[1];
    for (const tag of card.match(/<xt-[a-z]+ id="\d+" [^>]*>/g) ?? []) {
      const r = rectOf(tag);
      if (!r || / visible="false"/.test(tag)) continue;
      for (const [i, b] of nav.entries()) {
        const over = r[0] < b[2] && r[2] > b[0] && r[1] < b[3] && r[3] > b[1];
        assert.ok(!over, `${tag.match(/name="([^"]*)"/)[1]} on ${cardName} covers ${["Back", "Next"][i]}`);
      }
    }
  }
});

test("the Tour's newer cards work: colors, styled text, music, and motion", async () => {
  const tour = await readFile(fileURLToPath(new URL("./tour.xtstack.html", import.meta.url)), "utf8");
  const { h, ui, library } = await host({});
  library.addPicked("tour.xtstack.html", tour);
  await h.run(`open stack "tour.xtstack.html"
send "linkClicked Styled text" to field "Intro"
put the short name of this card
select word 2 of line 2 of field "Styled"
send "mouseUp" to button "Italic"
put the textStyle of word 2 of line 2 of field "Styled"
send "mouseUp" to button "Bold"
put the textStyle of word 2 of line 2 of field "Styled"
send "mouseUp" to button "Replace"
put word 2 of line 2 of field "Styled" && the textStyle of word 2 of line 2 of field "Styled"
go card "Colors"
put "0,128,255" into field "Any color"
send "mouseUp" to button "Use color"
put the backColor of graphic "Sample"
go card "Music"
send "xtPianoPress 61" to piano "Keys"
put the sound
send "mouseUp" to button "Play tune"
send "mouseUp" to button "Stop tune"
put the sound
go card "Motion"
send "mouseUp" to button "Sides"
put the polySides of graphic "Shape"
send "mouseUp" to button "Select"
put the number of lines in the selectedObjects
send "mouseUp" to button "Move"
put field "Motion status"
send "mouseUp" to button "Stop moving"
put word 1 to 2 of field "Motion status"
send "mouseUp" to button "Move"
wait 4 seconds with messages
put field "Motion status"`);
  // The wait hands the script on to the page's timer (CTL-14), as the
  // screen does: tick until nothing is left to run.
  for (let i = 0; i < 400 && h.idleMs !== null; i++) {
    await new Promise((r) => setTimeout(r, Math.min(h.idleMs, 50)));
    await h.tick();
  }
  assert.deepEqual(ui.out, [
    "Styled text", "bold,italic", "italic", "cat italic", "0,128,255", "harpsichord", "done", "6", "2",
    // MOV-2: the ball moves without waiting, stops, and says it arrived.
    "Moving...", "Stopped at", "Arrived at 330,180",
  ]);
});

test("the Tour's Paths card reads curves, points, and points as a path", async () => {
  const tour = await readFile(fileURLToPath(new URL("./tour.xtstack.html", import.meta.url)), "utf8");
  const { h, ui, library } = await host({});
  library.addPicked("tour.xtstack.html", tour);
  await h.run(`open stack "tour.xtstack.html"
go card "Paths"
put the editMode of graphic "Wave"
repeat for each item tB in "Read path,Read points,Points as path,Make it a path"
  send "mouseUp" to button tB
  put field "Path"
end repeat
put the points of graphic "Star" is empty`);
  const star = "M310 72 L322 104 L356 106 L330 128 L340 164 L310 144 L280 164 L290 128 L264 106 L298 104 Z";
  assert.deepEqual(ui.out, [
    "polygon",
    "M0 60 C30 0 70 0 100 60 S170 120 200 60",
    "310,72 322,104 356,106 330,128 340,164 310,144 280,164 290,128 264,106 298,104",
    star,
    star,
    "true",
  ]);
});

test("the Tour's Buttons and Windows cards work", async () => {
  // BTN-4, WID-3, PRT-14; WIN-20, WIN-31 to WIN-33.
  const tour = await readFile(fileURLToPath(new URL("./tour.xtstack.html", import.meta.url)), "utf8");
  const { h, ui, library } = await host({});
  library.addPicked("tour.xtstack.html", tour);
  await h.setHostInfo({ screenRects: "0,0,800,600", workingScreenRects: "0,25,800,600", screenPixelScales: "2" });
  await h.run(`open stack "tour.xtstack.html"
go card "Buttons"
put the style of button "Shadow" && the number of svgIcons
send "mouseUp" to widget "Star"
put the hilite of widget "Star"
go card "Windows"
repeat for each item tB in "Zoom card,Scale window,Screens,Size limits"
  send "mouseUp" to button tB
  put line 1 of field "Window info"
end repeat
put the scaleFactor of this card && the scaleFactor of this stack && the maxWidth of this stack
go card "Buttons"
put the number of svgIcons && the scaleFactor of this stack && the scaleFactor of card "Windows"`);
  assert.deepEqual(ui.out, [
    "shadow 3",
    "true",
    "This card's scaleFactor is 1.5. The window keeps its size, and scrolls when the card is larger.",
    "The stack's scaleFactor is 0.75. Its rect is still 40,50,540,350.",
    "Screens: 1",
    "Drag the window's corner: it stays from 400 to 650 wide. Press again to lift the limits.",
    "1.5 0.75 650",
    "3 1 1",
  ]);
});

test("the Tour's Painting card paints with mirrors and a script", async () => {
  // PNT-1 to PNT-7: the card's tools and the image's own settings.
  const tour = await readFile(fileURLToPath(new URL("./tour.xtstack.html", import.meta.url)), "utf8");
  const { h, ui, library } = await host();
  library.addPicked("tour.xtstack.html", tour);
  await h.run(`open stack "tour.xtstack.html"
go card "Painting"
put the label of button "Mirrors"
send "mouseUp" to button "Mirrors"
put the brushMirrors of image "Canvas" && the label of button "Mirrors"
set the hilite of button "Draw Multiple" to true
send "mouseUp" to button "Draw Multiple"
put the brushMultiples of image "Canvas"
send "mouseUp" to button "Kaleidoscope"
put the tool && (the number of bytes of the imageData of image "Canvas") && (the imageData of image "Canvas" is not binaryEncode("x", 240 * 186 * 4)) && the number of images
send "mouseUp" to button "Clear"
put the text of image "Canvas" is empty
go next card
put the tool`);
  assert.deepEqual(ui.out, ["Mirrors: 4", "5 Mirrors: 5", "true", "browse tool 178560 true 1", "true", "browse tool"]);
});

test("the Tour's Tables card works", async () => {
  // TBL-1 to TBL-11, PCK-1: a dataSheet, a pick from its first column, a
  // total of its third, and closeCell after a cell is edited.
  const tour = await readFile(fileURLToPath(new URL("./tour.xtstack.html", import.meta.url)), "utf8");
  const { h, ui, library } = await host({ pick: { button: 1, lines: [3] } });
  library.addPicked("tour.xtstack.html", tour);
  await h.run(`open stack "tour.xtstack.html"
go card "Tables"
send "mouseUp" to button "Pick a fruit"
put field "Answer"
send "mouseUp" to button "Total"
put field "Answer"
send "mouseUp" to button "As CSV"
put field "Answer"
put the columnDelimiter is tab
send "mouseUp" to button "Syntax"
put line 5 of field "Answer"
put "1.00" into cell 2, 3 of field "Sheet"
send "closeCell 2, 3" to field "Sheet"
put field "Answer"
put the colNames of field "Sheet"`);
  const picked = ui.seen.find((s) => s[0] === "pick");
  assert.deepEqual(picked, ["pick", "Which fruit?", ["Apple", "Banana", "Cherry", "Grape"], ["Cancel", "OK"], false]);
  assert.deepEqual(ui.out, [
    "You picked Cherry.",
    "The prices add up to 6.15.",
    "Apple,red,0.40\nBanana,yellow,0.25\nCherry,dark red,3.00\nGrape,green,2.50",
    "true",
    "split t by column, combine t by column (or by row): a table to an array and back",
    'Row 2, column 3 is now "1.00".',
    "Fruit\nColor\nPrice",
  ]);
});

test("the Tour's Data grids card works", async () => {
  // DGR-1 to DGR-11: a table and a form showing the same records.
  const tour = await readFile(fileURLToPath(new URL("./tour.xtstack.html", import.meta.url)), "utf8");
  const { h, ui, library } = await host({});
  library.addPicked("tour.xtstack.html", tour);
  await h.run(`open stack "tour.xtstack.html"
go card "Data grids"
put the dgNumberOfRecords of dataGrid "Table" && the dgNumberOfRecords of dataGrid "Form"
put field "Name" of the dgDataControlOfLine[2] of dataGrid "Form" && "-" && field "Price" of the dgDataControlOfLine[2] of dataGrid "Form"
send "mouseUp" to button "Sort by price"
put field "Name" of the dgDataControlOfLine[1] of dataGrid "Form"
send "mouseUp" to button "Add a row"
put the dgNumberOfRecords of dataGrid "Table" && the dgNumberOfRecords of dataGrid "Form"
send "mouseUp" to button "5,000 rows"
put the dgNumberOfRecords of dataGrid "Form" && word 1 to 6 of field "Told"
set the dgVScroll of dataGrid "Form" to 90000
put field "Name" of the dgDataControlOfLine[2501] of dataGrid "Form"
set the dgHilitedLine of dataGrid "Table" to 3
send "selectionChanged" to dataGrid "Table"
put field "Told"
send "mouseUp" to button "Start again"
put the dgNumberOfRecords of dataGrid "Table" && field "Name" of the dgDataControlOfLine[1] of dataGrid "Form"
send "mouseUp" to button "Drag rows"
repeat with i = 1 to the number of buttons of dataGrid "Form"
  if the dgLine of button i of dataGrid "Form" is 1 then put the long id of button i of dataGrid "Form" into tHandle
end repeat
dispatch "xtGrabRow" to tHandle with the top of tHandle
dispatch "xtDragRow" to tHandle with the top of tHandle + 36
dispatch "xtDropRow" to tHandle
get the dgDataOfLine[2] of dataGrid "Table"
put it["Fruit"] && field "Told"`);
  assert.deepEqual(ui.out, [
    "5 5",
    "Cherry - 3.00 each",
    "Banana",
    "6 6",
    "5000 5,000 records made and shown in",
    "Fruit 2501",
    "Line 3: Fruit 3, 1.11",
    "5 Apple",
    "Apple Line 1 is now line 2.",
  ]);
});

test("the Tour's Fonts card has its own font, and loads, keeps, and lets go of another", async () => {
  // FNT-8, FNT-10. The font is the one tools/tour-font.mjs makes.
  const tour = await readFile(fileURLToPath(new URL("./tour.xtstack.html", import.meta.url)), "utf8");
  const held = tour.match(/at="\[&quot;Tour Pixels\.ttf&quot;\]" type="data">([^<]*)</)[1];
  assert.deepEqual(new Uint8Array(Buffer.from(held, "base64")), tourFont());
  const { h, ui, library } = await host({ file: { name: "runes.ttf", text: "", bytes: testFont("Test Runes") } });
  library.addPicked("tour.xtstack.html", tour);
  await h.run(`open stack "tour.xtstack.html"
go card "Fonts"
put ("Tour Pixels" is among the lines of the fontNames) && line 1 of button "Font"
send "mouseUp" to button "Keep"
put field "Said"
send "menuPick serif" to button "Font"
put the textFont of field "Sample"
send "mouseUp" to button "Load"
put the textFont of field "Sample" && "-" && field "Said"
send "mouseUp" to button "Keep"
put the customKeys["xtFonts"] of this stack
remove font file "runes.ttf" from this stack
send "mouseUp" to button "Let go"
put the textFont of field "Sample" && ("Test Runes" is among the lines of the fontNames)`);
  assert.deepEqual(ui.out, [
    "true Tour Pixels",
    "Load a font first.",
    "serif",
    "Test Runes - Test Runes is loaded, for this program only: start using font file",
    "Tour Pixels.ttf\nrunes.ttf",
    "Tour Pixels false",
  ]);
});

test("the Tour's Lists and dictionaries card works", async () => {
  // ARR-14 to ARR-17: a list changed by element, a dictionary's keys in the
  // order added, the kinds, JSON, and the synonyms.
  const tour = await readFile(fileURLToPath(new URL("./tour.xtstack.html", import.meta.url)), "utf8");
  const { h, ui, library } = await host({});
  library.addPicked("tour.xtstack.html", tour);
  await h.run(`open stack "tour.xtstack.html"
go card "Lists and dictionaries"
send "mouseUp" to button "Add a fruit"
put field "Basket"
send "mouseUp" to button "Take the first"
put line 1 of field "Basket"
send "mouseUp" to button "A dictionary"
put line 3 of field "Answer"
send "mouseUp" to button "Which kind?"
put line 3 of field "Answer"
send "mouseUp" to button "As JSON"
put line 1 of field "Answer"
send "mouseUp" to button "Synonyms"
put line 4 of field "Answer"`);
  assert.deepEqual(ui.out, [
    "element 1: apple\nelement 2: pear\nelement 3: kiwi\n",
    "element 1: pear",
    "the keys, in the order added: name, born, languages",
    '{"1": 1} is a sequence: true (is a looks at the keys)',
    'the JSON of tBasket: ["pear","kiwi"]',
    "is a list, is strictly a list, as a list: the same as with sequence",
  ]);
});

test("the Tour's Lists and lines, Choosing and finding, and Screen and paper cards work", async () => {
  const tour = await readFile(fileURLToPath(new URL("./tour.xtstack.html", import.meta.url)), "utf8");
  const { h, ui, library } = await host({});
  library.addPicked("tour.xtstack.html", tour);
  await h.run(`open stack "tour.xtstack.html"
go card "Lists and lines"
send "mouseUp" to button "Bullets"
put the listStyle of line 1 to 2 of field "Page" && the listStyle of line 2 to 4 of field "Page"
select line 1 of field "Page"
send "mouseUp" to button "Center"
send "mouseUp" to button "Border"
put the textAlign of line 1 of field "Page" && the borderWidth of line 1 of field "Page"
send "mouseUp" to button "Reset"
put "[" & the listStyle of line 2 of field "Page" & the textAlign of line 1 of field "Page" & the borderWidth of line 1 of field "Page" & "]"
go card "Choosing and finding"
put the number of lines of the text of button "Find a color" > 100
set the label of button "Find a color" to "tomato"
send "textChanged" to button "Find a color"
put field "Chosen" && the backColor of graphic "Found"
send "menuPick Pear" to button "Fruit"
put field "Chosen"
send "scrollbarDrag 75" to scrollbar "Slider"
put the thumbPosition of scrollbar "Progress" && field "Chosen"
go card "Music"
put empty into tUnknown
repeat for each line tLine in the text of button "Instrument"
  if tLine begins with tab and gsInstrumentNumber(char 2 to -1 of tLine) is not a number then put tLine & cr after tUnknown
end repeat
put "[" & tUnknown & "]"
send "menuPick Brass|French Horn" to button "Instrument"
put the label of button "Instrument" && gsInstrumentNumber(the label of button "Instrument")
go card "Screen and paper"
send "mouseUp" to button "Shaped window"
put the short name of this stack && (the windowShape of this stack is the id of image "Shape")
send "mouseUp" to button "Pop"
put "Balloon" is among the lines of the openStacks`);
  assert.deepEqual(ui.out, [
    "mixed disc",
    "center 1",
    "[]",
    "true",
    "Color: tomato tomato",
    "Fruit: Pear",
    "75 Slider: 75",
    "[]",
    "French Horn 61",
    "Balloon true",
    "false",
  ]);
});

test("the Tour's Pictures and Editing cards work", async () => {
  const tour = await readFile(fileURLToPath(new URL("./tour.xtstack.html", import.meta.url)), "utf8");
  const { h, ui, library } = await host({});
  library.addPicked("tour.xtstack.html", tour);
  await h.run(`open stack "tour.xtstack.html"
go card "Pictures"
put char 1 to 4 of the svgXML of image "Drawing"
go card "Editing"
send "mouseUp" to button "Edit or browse"
put the tool
select graphic "Disc" and graphic "Gem"
send "mouseUp" to button "Clone"
put the number of graphics
select graphic "Disc" and graphic "Gem"
send "mouseUp" to button "Group"
put word 1 of the selectedObjects
send "mouseUp" to button "Ungroup"
put the number of graphics
put the right of field "Stretchy" && the right of button "Follows" into tBefore
set the width of this stack to the width of this stack + 100
put tBefore && the right of field "Stretchy" && the right of button "Follows"
go next card
put the tool`);
  assert.deepEqual(ui.out, ["<svg", "pointer tool", "5", "group", "5", "374 484 474 584", "browse tool"]);
});

test("a menu's Paste goes on the card in front, never in a palette", async () => {
  // WIN-40 (maintainer's report, 2026-12-19): opening the palette leaves it
  // the default stack; a menu acts on the stack the person works in.
  const { h, ui, library } = await host({});
  for (const name of ["menubar.xtstack.html", "tools.xtstack.html"]) {
    library.addPicked(name, await readFile(fileURLToPath(new URL(`./${name}`, import.meta.url)), "utf8"));
  }
  await h.run(`create button "Mine"
set the name of this stack to "Work"
open stack "menubar.xtstack.html"
put "button id" && the short id of button "Edit" of stack "Menubar" && "of stack id" && the short id of stack "Menubar"
go stack "Work"
copy button "Mine"`);
  const edit = ui.out.pop();
  const count = async () => {
    await h.run('put (the number of controls of stack "Work") & "," & (the number of controls of stack "Tools")');
    return ui.out.pop().split(",").map(Number);
  };
  await h.run('open stack "tools.xtstack.html"\npalette stack "Tools"');
  const [work, tools] = await count();
  await h.chooseMenuItem(edit, "Paste");
  assert.deepEqual(await count(), [work + 1, tools]);
  // With only palettes open, there is nowhere to put it.
  await h.run('palette stack "Work"');
  await h.chooseMenuItem(edit, "Paste");
  assert.deepEqual(await count(), [work + 1, tools]);
});

test("a system menu's pick goes by its line, though the items are numbers", async () => {
  // MNU-51: line 4 of the sizes is 12, and there is also an item called 9.
  const { h, ui } = await host({});
  await h.run(`create button "Size"
set the style of button "Size" to "menu"
set the text of button "Size" to "9" & return & "10" & return & "11" & return & "12" & return & "14" & return & "16" & return & "18" & return & "20" & return & "24"
set the script of button "Size" to "on menuPick p; put p; end menuPick"
put the long id of button "Size"`);
  const menu = ui.out.pop();
  await h.chooseMenuItem(menu, { line: 9 });
  assert.equal(ui.out.pop(), "24");
  await h.chooseMenuItem(menu, "9");
  assert.equal(ui.out.pop(), "9");
  await assert.rejects(h.chooseMenuItem(menu, { line: 12 }), /no item/);
});

test("the Tools palette's width icons, numbers, and labels follow light and dark", async () => {
  // TL-12: dark ink on a light window, light ink on a dark one.
  const { h, ui, library } = await host({});
  library.addPicked("tools.xtstack.html", await readFile(fileURLToPath(new URL("./tools.xtstack.html", import.meta.url)), "utf8"));
  await h.run('open stack "tools.xtstack.html"\npalette stack "Tools"');
  const ink = async () => {
    await h.run('send "toolsApplyInk" to card 1 of stack "Tools"\nput the foregroundColor of field "sw value gline" of stack "Tools" && the foregroundColor of graphic "sw icon gline" of stack "Tools" && the foregroundColor of field "sw label fill" of stack "Tools"');
    return ui.out.pop().trim();
  };
  await h.run('set the stackAppearance of stack "Tools" to "light"');
  assert.equal(await ink(), "40,40,40 40,40,40 40,40,40");
  await h.run('set the stackAppearance of stack "Tools" to "dark"');
  // TL-23: FILL's label sits on its light swatch box, so it stays dark.
  assert.equal(await ink(), "235,235,235 235,235,235 40,40,40");
});

test("graphics drawn with the Tools palette start flat, even after it resets the templates (PRT-23)", async () => {
  const { h, ui, library } = await host({});
  library.addPicked("tools.xtstack.html", await readFile(fileURLToPath(new URL("./tools.xtstack.html", import.meta.url)), "utf8"));
  await h.run('open stack "tools.xtstack.html"\npalette stack "Tools"');
  await h.run('send "toolsApplyTemplates rect" to card 1 of stack "Tools"\nput the threeD of the templateGraphic && the threeD of the templateField && the threeD of the templateButton');
  assert.equal(ui.out.pop().trim(), "false false true");
});

test("only the colors have swatch boxes; the shapes and Draw Filled are drawn in the ink (TL-23)", async () => {
  const { h, ui, library } = await host({});
  library.addPicked("tools.xtstack.html", await readFile(fileURLToPath(new URL("./tools.xtstack.html", import.meta.url)), "utf8"));
  await h.run('open stack "tools.xtstack.html"\npalette stack "Tools"');
  const ask = async (expr) => {
    await h.run(`put ${expr}`);
    return ui.out.pop().trim();
  };
  const part = (kind, name) => `${kind} "${name}" of stack "Tools"`;
  for (const key of ["pfilled", "brushshape", "sprayshape", "erasershape"]) {
    assert.equal(await ask(`the visible of ${part("graphic", `sw color ${key}`)}`), "false", `no box on ${key}`);
    assert.equal(await ask(`the blendLevel of ${part("graphic", `sw card ${key}`)}`), "100", `a clear frame on ${key}`);
  }
  for (const key of ["fill", "stroke", "brush", "pen"]) {
    assert.equal(await ask(`the visible of ${part("graphic", `sw color ${key}`)}`), "true", `${key} keeps its box`);
  }
  await h.run('set the stackAppearance of stack "Tools" to "dark"\nsend "toolsRefreshSwatches" to stack "Tools"');
  assert.match(await ask(`the svgXML of ${part("image", "sw shape brushshape")}`), /fill='rgb\(235,235,235\)'/);
  assert.equal(await ask(`the foregroundColor of ${part("graphic", "sw filled pfilled")}`), "235,235,235");
  await h.run('set the stackAppearance of stack "Tools" to "light"\nsend "toolsRefreshSwatches" to stack "Tools"');
  assert.match(await ask(`the svgXML of ${part("image", "sw shape brushshape")}`), /fill='rgb\(40,40,40\)'/);
  assert.equal(await ask(`the foregroundColor of ${part("graphic", "sw filled pfilled")}`), "40,40,40");
});

test("the Tools palette chooses the tool, and follows it", async () => {
  // EDM-1, TL-7. Opened beside the Tour, as the page does, and opened
  // again. The press picks a tool, and the palette follows one a script
  // chooses.
  const { h, ui, library } = await host({});
  for (const name of ["tour.xtstack.html", "tools.xtstack.html"]) {
    library.addPicked(name, await readFile(fileURLToPath(new URL(`./${name}`, import.meta.url)), "utf8"));
  }
  await h.run('open stack "tour.xtstack.html"\nclose stack id 1');
  for (let i = 0; i < 2; i++) await h.run('if there is no stack "Tools" then open stack "tools.xtstack.html"\npalette stack "Tools"');
  await h.run(`function lights
  return the hilite of button "browse" of stack "Tools" && the hilite of button "pointer" of stack "Tools"
end lights
put the mode of stack "Tools" && lights()
send "mouseDown" to button "pointer" of stack "Tools"
put the tool && lights()
choose browse tool
put the tool && lights()
put the number of fields of card 1 of stack "Tour" into tBefore
send "mouseDown" to button "field" of stack "Tools"
send "mouseDoubleDown" to button "field" of stack "Tools"
put the tool && (the number of fields of card 1 of stack "Tour" - tBefore) && word 1 of the selectedObject
put the rect of last field of card 1 of stack "Tour" && (the width of stack "Tour" div 2)
send "mouseDown" to button "datasheet" of stack "Tools"
put the tool && the style of the templateField && the mediaTalkAddressing of the templateField && the colWidth of the templateField
send "mouseDown" to button "browser" of stack "Tools"
put the number of browsers of card 1 of stack "Tour" && the width of last browser of card 1 of stack "Tour" && the tool
put the cClosed of stack "Tools" into tClosed
send "mouseUp" to graphic "tri controls" of stack "Tools"
put (the cClosed of stack "Tools" is not tClosed) && ("controls" is among the items of the cClosed of stack "Tools")
send "mouseUp" to graphic "tri controls" of stack "Tools"
set the cCols of stack "Tools" to 1
send "toolsLayout" to card 1 of stack "Tools"
set the width of stack "Tools" to 8 + 3 * 117
put the cCols of stack "Tools"
put the width of stack "Tools" & "," & the height of stack "Tools" into tSize
set the rect of stack "Tools" to (item 1 to 2 of the rect of stack "Tools") & "," & (item 3 of the rect of stack "Tools" - 5) & "," & (item 4 of the rect of stack "Tools" - 90)
put (the width of stack "Tools" & "," & the height of stack "Tools" is tSize) && (item 3 to 4 of the rect of button "grip hit" of stack "Tools" is tSize)
choose pointer tool
close stack "Tools"
put the tool && the number of lines in the frontScripts`);
  assert.deepEqual(ui.out, [
    "4 true false", "pointer tool false true", "browse tool true false",
    // TL-4: a double-click on an object tool puts one in the card's middle.
    "field tool 1 field", ui.out[4],
    // TL-5: a table field made ready as a dataSheet, and a browser part
    // from the browser widget's item.
    "field tool table true 100", "1 320 pointer tool",
    // A triangle icon opens and closes its section as its header does.
    "true true",
    // Dragging the window's corner wider reflows the tools into columns.
    ui.out[8],
    // A resize that keeps the columns gives the window back the tools' size,
    // so its corner stays at the palette's resize triangle.
    "true true",
    "browse tool 0",
  ]);
  assert.ok(Number(ui.out[8]) >= 2, `more columns, not ${ui.out[8]}`);
  const [rect, middle] = ui.out[4].split(" ");
  const [l, , r] = rect.split(",").map(Number);
  assert.equal((l + r) / 2, Number(middle), "in the middle of the card");
  assert.equal(r - l, 250, "a field 250 wide");
});

test("when the IDE starts, new graphics, fields, and groups are flat, and buttons beveled", async () => {
  // PRT-23: the Menubar stack's openStack sets the IDE's templates.
  const { h, ui, library } = await host({});
  library.addPicked("menubar.xtstack.html", await readFile(fileURLToPath(new URL("./menubar.xtstack.html", import.meta.url)), "utf8"));
  await h.run('open stack "menubar.xtstack.html"');
  await h.run('create graphic "g"\ncreate field "f"\ncreate group "p"\ncreate button "b"\nput the threeD of graphic "g" && the threeD of field "f" && the threeD of group "p" && the threeD of button "b"');
  assert.equal(ui.out.pop().trim(), "false false false true");
});

test("the Menubar stack's menus open stacks and the Tools palette", async () => {
  // MNU-16: the page opens it, hidden, before the Tour; its menus become the
  // defaultMenubar, which the page draws at its top.
  const other = '<!doctype html><xt-stack id="9" name="Other" rect="0,0,200,100"><xt-card id="2"></xt-card></xt-stack>';
  const { h, ui, library } = await host({ file: { name: "other.xtstack.html", text: other } });
  for (const name of ["menubar.xtstack.html", "tools.xtstack.html", "tour.xtstack.html"]) {
    library.addPicked(name, await readFile(fileURLToPath(new URL(`./${name}`, import.meta.url)), "utf8"));
  }
  await h.run('open stack "menubar.xtstack.html"\nopen stack "tour.xtstack.html"\nclose stack id 1');
  // The Tour keeps its size: its cards are laid out for it (maintainer,
  // 2026-12-12).
  await h.run('put the resizable of stack "Tour"');
  assert.equal(ui.out.pop(), "false");
  const view = h.view();
  assert.deepEqual(Object.values(view.menubar).map((m) => m.props.name), ["File", "Edit", "View", "Tools", "Windows", "Help"]);
  assert.ok(!describeWindows(view).some((w) => w.title === "Menubar"), "the stack isn't drawn");
  await h.run("put the short name of this stack");
  const menu = async (name, item) => {
    await h.run(`put "button id" && the short id of button "${name}" of stack "Menubar" && "of stack id" && the short id of stack "Menubar"`);
    await h.chooseMenuItem(ui.out.pop(), item);
  };
  // MNU-37: View goes through the front stack's cards and sets its look,
  // and marks the one it has. The Tour has no menubar of its own.
  const viewMenu = async () => {
    await h.run('send "mouseDown" to button "View" of stack "Menubar"\nput the text of button "View" of stack "Menubar"');
    return ui.out.pop().split("\n").slice(5);
  };
  assert.deepEqual(await viewMenu(), ["Light Appearance", "Dark Appearance", "!rSystem Appearance"]);
  await menu("View", "Dark Appearance");
  assert.deepEqual(await viewMenu(), ["Light Appearance", "!rDark Appearance", "System Appearance"]);
  const card = async (item) => {
    await menu("View", item);
    await h.run('put the number of this card of stack "Tour" && the stackAppearance of stack "Tour" && the menubar of stack "Tour"');
    return ui.out.pop().trim();
  };
  assert.equal(await card("Last Card"), "30 dark");
  assert.equal(await card("Previous Card"), "29 dark");
  assert.equal(await card("First Card"), "1 dark");
  assert.equal(await card("Next Card"), "2 dark");
  await menu("View", "First Card");
  await menu("View", "System Appearance");
  await menu("Tools", "Tools Palette");
  await menu("Tools", "Edit");
  await h.run('put the mode of stack "Tools" && the tool');
  await menu("Tools", "Browse");
  await menu("File", "Open Stack...");
  await h.run("put the short name of this stack && the tool");
  assert.deepEqual(ui.out, ["Tour", "4 pointer tool", "Other browse tool"]);
  // MSG-7: Tools > Message Box opens the palette again once it is closed.
  // (`get` first: a `put` would open it too.)
  const isOpen = 'get ("Message Box" is among the lines of the openStacks) && the visible of stack "Message Box"\nput it';
  await h.run(`close stack "Message Box"\n${isOpen}`);
  await h.run('close stack "Message Box"');
  await menu("Tools", "Message Box");
  // MNU-24: the Edit menu's items, and Select All with the Pointer tool.
  await h.run('put the text of button "Edit" of stack "Menubar"');
  assert.equal(ui.out.pop(), "Undo/Z\nRedo/^@Z\n-\nCut/X\nCopy/C\nPaste/V\nClear\nDuplicate/D\n-\nSelect All/A\nDeselect All");
  // MNU-41: the IDE's shortcuts, Command on a Mac, Control elsewhere.
  const key = (letter, held, mac) => {
    const found = findShortcut(h.view(), letter, false, held, mac);
    const item = found && Object.values(h.view().menubar).find((m) => m.ref === found.ref);
    return found ? `${item?.props?.name} ${found.choice}` : null;
  };
  assert.equal(key("m", { metaKey: true }, true), "Tools 11");
  assert.equal(key("t", { ctrlKey: true }, false), "Tools 1");
  assert.equal(key("z", { metaKey: true }, true), "Edit 1");
  assert.equal(key("z", { metaKey: true, shiftKey: true }, true), "Edit 2");
  assert.equal(key("z", { ctrlKey: true, shiftKey: true }, false), "Edit 2");
  // MNU-25: Edit > Duplicate copies each selected object.
  await h.run('create stack "Dup"\nset the defaultStack to "Dup"\ncreate button "A"\ncreate field "B"\nchoose pointer tool\nselect button "A" and field "B"');
  await menu("Edit", "Duplicate");
  await h.run('put the number of controls of card 1 of stack "Dup"');
  assert.equal(ui.out.pop(), "4");
  // MNU-26: nothing selected: it asks about the card; Cancel, then
  // Duplicate; and a stack that can't be changed isn't asked about.
  await h.run('select empty\ngo stack "Dup"');
  await menu("Edit", "Duplicate");
  assert.deepEqual(ui.seen.at(-1), ["answer", "Duplicate this card?", ["Cancel", "Duplicate"]]);
  ui.replies.answer = 1;
  await menu("Edit", "Duplicate");
  await h.run('put the number of cards of stack "Dup"');
  assert.equal(ui.out.pop(), "2");
  const asked = ui.seen.length;
  await h.run('set the cantModify of stack "Dup" to true');
  await menu("Edit", "Duplicate");
  assert.equal(ui.seen.length, asked, "not asked");
  delete ui.replies.answer;
  await h.run('set the cantModify of stack "Dup" to false\nchoose browse tool\ndelete stack "Dup"');
  // IDE-4: File > Warn About Unsaved Stacks is checked while the warning
  // is on, and choosing it turns it off and on.
  let warns = true;
  globalThis.xtWarnAboutUnsaved = (on) => {
    if (on === true || on === false) warns = on;
    return String(warns);
  };
  let shows = true;
  globalThis.xtShowWarnings = (on) => {
    if (on === true || on === false) shows = on;
    return String(shows);
  };
  // SHL-2: File > Allow Shell Commands, checked while shell commands are on.
  let shell = false;
  globalThis.xtAllowShell = (on) => {
    if (on === true || on === false) shell = on;
    return String(shell);
  };
  const fileMenu = async (n = -2) => {
    await h.run(`send "mouseDown" to button "File" of stack "Menubar"\nput line ${n} of the text of button "File" of stack "Menubar"`);
    return ui.out.pop();
  };
  try {
    assert.equal(await fileMenu(), "!cWarn About Unsaved Stacks");
    await menu("File", "Warn About Unsaved Stacks");
    assert.equal(warns, false);
    assert.equal(await fileMenu(), "Warn About Unsaved Stacks");
    await menu("File", "Warn About Unsaved Stacks");
    assert.equal(warns, true);
    // IDE-19: File > Show Warnings, the same way.
    assert.equal(await fileMenu(-3), "!cShow Warnings");
    await menu("File", "Show Warnings");
    assert.equal(shows, false);
    assert.equal(await fileMenu(-3), "Show Warnings");
    assert.equal(await fileMenu(-1), "Allow Shell Commands");
    await menu("File", "Allow Shell Commands");
    assert.equal(shell, true);
    assert.equal(await fileMenu(-1), "!cAllow Shell Commands");
    assert.equal(await fileMenu(), "!cWarn About Unsaved Stacks", "the other item stays");
  } finally {
    delete globalThis.xtWarnAboutUnsaved;
    delete globalThis.xtShowWarnings;
    delete globalThis.xtAllowShell;
  }
  // IDE-3: Tools > Console asks the page to show its own window.
  let consoles = 0;
  globalThis.xtShowConsole = () => {
    consoles += 1;
    return "";
  };
  try {
    await menu("Tools", "Console");
  } finally {
    delete globalThis.xtShowConsole;
  }
  assert.equal(consoles, 1);
  await h.run(isOpen);
  assert.deepEqual(ui.out.slice(-2), ["false true", "true true"]);
  // WIN-22: an IDE stack pushed above the screen's working area comes back
  // below its top when it is chosen again; a person's own stack is left
  // where it is.
  h.setHostInfo({ screenRects: "0,0,800,600", workingScreenRects: "0,25,800,600" });
  await h.run('set the rect of stack "Tools" to 20,-40,108,64\nset the top of stack "Tour" to -40');
  await menu("Tools", "Tools Palette");
  // Its height is the tools' again: a resize fits it back to them (two
  // columns on this short screen, since the Search Field joined Controls).
  await h.run('put (item 2 of the effective rect of stack "Tools") && the height of stack "Tools" && the top of stack "Tour"');
  assert.equal(ui.out.at(-1), "25 496 -40");
  // Dragged to one column, it takes no fewer columns than fit on the
  // screen, so its resize triangle can be reached.
  await h.run('set the width of stack "Tools" to 60\nput the cCols of stack "Tools" && the bottom of stack "Tools"');
  const [cols, bottom] = ui.out.at(-1).split(" ").map(Number);
  assert.ok(cols > 1 && bottom <= 600, `${cols} columns, bottom at ${bottom}`);
  // TL-27: at most as many columns as the screen has room for, and 10; the
  // window's own limits stop a drag there.
  const widest = 'set the width of stack "Tools" to 4000\nput (the cCols of stack "Tools") && (the width of stack "Tools" is the maxWidth of stack "Tools") && (the width of stack "Tools" <= 800)';
  await h.run(widest);
  const [most, atLimit, fits] = ui.out.at(-1).split(" ");
  assert.ok(Number(most) > 4 && Number(most) < 10, `${most} columns on a small screen`);
  assert.deepEqual([atLimit, fits], ["true", "true"]);
  h.setHostInfo({ screenRects: "0,0,2000,1200", workingScreenRects: "0,25,2000,1200" });
  await h.run(widest);
  assert.equal(ui.out.at(-1), "10 true false");
  // MNU-22: File > New Stack makes "Untitled 1", then "Untitled 2", each
  // shown in a window and in front.
  await menu("File", "New Stack");
  await h.run("put the short name of the topStack && the visible of the topStack");
  await menu("File", "New Stack");
  await h.run("put the short name of the topStack");
  assert.deepEqual(ui.out.slice(-2), ["Untitled 1 true", "Untitled 2"]);
  // IDE-1: Help > Dictionary shows the dictionary's page in a window.
  await menu("Help", "Dictionary");
  await h.run('put the short name of this stack && the url of browser "Page" of stack "Dictionary"');
  assert.equal(ui.out.at(-1), "Dictionary dictionary.html");
  // GDE-2: Help > User Guide shows the guide's page the same way.
  await h.run('send "menuPick" && quote & "User Guide" & quote to button "Help" of stack "Menubar"');
  await h.run('put the url of browser "Page" of stack "User Guide"\nclose stack "User Guide"');
  assert.equal(ui.out.at(-1), "guide.html");
  // WIN-35, MNU-23: the Windows menu is filled when it gets mouseDown: a
  // person's windows, then the IDE's, front to back, the front one checked.
  await h.run(`send "mouseDown" to button "Windows" of stack "Menubar"
put the text of button "Windows" of stack "Menubar"`);
  assert.equal(
    ui.out.at(-1),
    "Gather All Windows\n-\nUntitled 2\nUntitled 1\nOther\nTour\n-\n!cDictionary\nTools\nMessage Box",
  );
  await menu("Windows", "Tour");
  await h.run("put the short name of the topStack");
  assert.equal(ui.out.at(-1), "Tour");
  // WIN-36: Gather All Windows steps the title bars down and right from
  // the working screenRect's top left, the front window last, and the
  // palettes, which float above, after the ordinary windows.
  await menu("Windows", "Gather All Windows");
  await h.run(`repeat for each line t in the windows
  if the visible of stack t then put t && item 1 to 2 of the effective rect of stack t & return after r
end repeat
put r`);
  assert.equal(
    ui.out.at(-1),
    "Tour 104,129\nDictionary 80,105\nUntitled 2 56,81\nUntitled 1 32,57\nTools 152,177\nMessage Box 128,153\nOther 8,33\n",
  );
});

test("File > Close Stack closes the front stack; Close and Remove from Memory takes its file out (WIN-46)", async () => {
  const { h, ui, library } = await host();
  library.addPicked("menubar.xtstack.html", await readFile(fileURLToPath(new URL("./menubar.xtstack.html", import.meta.url)), "utf8"));
  await h.run('open stack "menubar.xtstack.html"');
  const menu = async (name, item) => {
    await h.run(`put "button id" && the short id of button "${name}" of stack "Menubar" && "of stack id" && the short id of stack "Menubar"`);
    await h.chooseMenuItem(ui.out.pop(), item);
  };
  await h.run('create stack "Shut"\ncreate stack "Main"\ncreate stack "Sub"\nset the mainStack of stack "Sub" to "Main"\ngo stack "Main"\ngo stack "Sub"\ngo stack "Shut"');
  await menu("File", "Close Stack");
  await h.run('put (there is a stack "Shut") && ("Shut" is among the lines of the openStacks)');
  assert.equal(ui.out.at(-1), "true false");
  await h.run('go stack "Sub"');
  await menu("File", "Close and Remove from Memory");
  await h.run('put (there is a stack "Main") && (there is a stack "Sub") && (there is a stack "Shut")');
  assert.equal(ui.out.at(-1), "false false true");
});

test("the Edit menu's Undo and Redo go through what was changed", async () => {
  // EDM-10: a button moved with the mouse, then back and forth.
  const { h, ui, library } = await host({});
  for (const name of ["menubar.xtstack.html", "tools.xtstack.html"]) {
    library.addPicked(name, await readFile(fileURLToPath(new URL(`./${name}`, import.meta.url)), "utf8"));
  }
  await h.run(`create button "A"
set the rect of button "A" to "10,10,60,40"
set the grid to false
put "card id" && the short id of this card && "of stack id" && the short id of this stack
open stack "tools.xtstack.html"
palette stack "Tools"
choose pointer tool`);
  const card = ui.out.shift();
  await h.run(`open stack "menubar.xtstack.html"
put "button id" && the short id of button "Edit" of stack "Menubar" && "of stack id" && the short id of stack "Menubar"`);
  const edit = ui.out.shift();
  await h.edit("press", card, { x: 20, y: 20 });
  await h.edit("move", card, { dx: 30, dy: 5 });
  await h.run('put the rect of button "A" of stack id 1');
  await h.chooseMenuItem(edit, "Undo");
  await h.run('put the rect of button "A" of stack id 1');
  await h.chooseMenuItem(edit, "Redo");
  await h.run('put the rect of button "A" of stack id 1');
  assert.deepEqual(ui.out, ["40,15,90,45", "10,10,60,40", "40,15,90,45"]);
});

test("a path's handle is previewed through the host, then set", async () => {
  // GRC-6: the preview changes nothing; the edit does.
  const { h, ui } = await host({});
  await h.run(`create graphic "P"
set the svgPath of graphic "P" to "M0 0 L100 0 L100 100"
set the rect of graphic "P" to "0,0,102,102"
set the editMode of graphic "P" to "polygon"
put "card id" && the short id of this card && "of stack id" && the short id of this stack`);
  const card = ui.out.shift();
  const data = { control: "graphic id 3 of stack id 1", index: 3, x: 101, y: 51 };
  const made = h.pathPreview(card, data);
  assert.equal(made.svgpath, "M0 0 L100 0 L100 50");
  assert.equal(made.rect, "0,0,102,52");
  await h.run(`put the svgPath of graphic "P"`);
  await h.edit("point", card, data);
  await h.run(`put the svgPath of graphic "P"`);
  assert.deepEqual(ui.out, ["M0 0 L100 0 L100 100", "M0 0 L100 0 L100 50"]);
});

test("a point is curved, and one added on a line, through the host", async () => {
  // GRC-11: double-click on a point; GRC-12: Option-double-click on a line.
  const { h, ui } = await host({});
  await h.run(`create graphic "P"
set the style of graphic "P" to "line"
set the points of graphic "P" to "10,10" & return & "60,10" & return & "110,10"
set the editMode of graphic "P" to "polygon"
put "card id" && the short id of this card && "of stack id" && the short id of this stack`);
  const card = ui.out.shift();
  assert.equal(await h.edit("addPoint", card, { x: 30, y: 11 }), true);
  await h.run(`put the points of graphic "P"`);
  assert.equal(ui.out.shift(), "10,10\n30,10\n60,10\n110,10");
  assert.equal(await h.edit("curve", card, { control: "graphic id 3 of stack id 1", index: 2 }), true);
  await h.run(`put (the points of graphic "P" is empty) && (the svgPath of graphic "P" contains "C")`);
  assert.deepEqual(ui.out, ["true true"]);
});

test("the Tour's sample script runs in the Message Box without errors", async () => {
  // MSG-4: the Tour's "Try the language" card puts its sample in the
  // Message Box's Script tab, and Run runs it on that card, as a person
  // clicking the two buttons would.
  const tour = await readFile(fileURLToPath(new URL("./tour.xtstack.html", import.meta.url)), "utf8");
  const { h, ui, library } = await host({});
  library.addPicked("tour.xtstack.html", tour);
  await h.run('open stack "tour.xtstack.html"\nclose stack id 1');
  await h.run(`go card "Try the language" of stack "Tour"
send "mouseUp" to button "Try"
send "mouseUp" to button "Run" of card 1 of stack "Message Box"`);
  const shown = (ui.out.at(-1) ?? "").split("\n");
  assert.equal(shown[0], "Fruit starting with a: apricot,apple", ui.out.join(" | "));
  assert.ok(shown.includes("Hello, libreXTalk!"), ui.out.join(" | "));
  assert.ok(shown.includes("The Tour has 30 cards"), ui.out.join(" | "));
  assert.ok(shown.includes("Six times seven is 42.") && shown.includes("Month 12 of 2026"), ui.out.join(" | "));
  assert.ok(shown.includes("An empty item plus 5 is 5"), ui.out.join(" | "));
});

test("a picked file can be read as text and bytes, and a chosen name written", async () => {
  const bytes = new Uint8Array([104, 105, 0, 255]);
  const { h, ui, library } = await host({ file: { name: "data.bin", text: "hi", bytes }, ask: "notes.txt" });
  await h.run(`answer file "Pick one"
put the number of bytes in url ("binfile:" & it)
put byteToNum(byte 4 of url "binfile:data.bin")
ask file "Save as:"
put "saved text" into url ("file:" & it)
put url "file:notes.txt"`);
  assert.deepEqual(ui.out, ["4", "255", "saved text"]);
  assert.equal(new TextDecoder().decode(library.readFile("notes.txt")), "saved text");
  // By default everything is allowed; an educator's ceiling of 5 limits
  // scripts to the files the person chose (ULV-2, URL-3).
  await h.run('put "x" into url "file:other.txt"');
  h.setHostInfo({ maxUserLevel: "5" });
  await assert.rejects(h.run('put "y" into url "file:another.txt"'), /need user level 6/);
});

test("open file works on the page's files as on a disk, and stacks open from them", async () => {
  // STR-1: a picked file, opened, read, changed, and written back; a stack
  // a script wrote opens like any other file.
  const { h, ui, library } = await host({ file: { name: "list.txt", text: "pear\napple\n" } });
  await h.run(`answer file "Pick one"
open file it for update
read from file "list.txt" for 1 line
put it & the result
write "fig" & return to file "list.txt" at end
close file "list.txt"
put url "file:list.txt"
write "done" & return to stdout
create stack "Copy"
save this stack as "copy.xtstack.html"
put url "file:copy.xtstack.html" into url "file:moved.xtstack.html"
close this stack
open stack "moved.xtstack.html"
put the short name of this stack`);
  assert.deepEqual(ui.out, ["pear\n", "pear\napple\nfig\n", "done", "Copy"]);
  assert.equal(new TextDecoder().decode(library.readFile("list.txt")), "pear\napple\nfig\n");
  await assert.rejects(h.run('open process "ls" for read'), /does not allow running other programs/);
});

test("play gives the page a sound file, and the sound is done when it ends", async () => {
  // SND-2.
  const { h, ui } = await host({});
  await h.run('play "harpsichord" tempo 120 "c4q e"\nput the sound');
  assert.deepEqual(ui.out, ["harpsichord"]);
  assert.deepEqual(ui.seen, [["stop"], ["play", "harpsichord", "wav", false, 44 + 22050 * 2]]);
  ui.playing();
  await h.run("put the sound\nplay stop");
  assert.deepEqual(ui.out, ["harpsichord", "done"]);
  assert.deepEqual(ui.seen.at(-1), ["stop"]);
});

test("a loop waiting for the sound ends when the page hears it end (SND-11)", async () => {
  // Monty Python Sounds 1's keyboard: `repeat while the sound is not
  // "done"` locked up the page, which hears a sound end only between runs.
  const { h, ui } = await host({});
  ui.play = (sound, done) => {
    ui.seen.push(["play", sound.name]);
    setTimeout(done, 30);
  };
  const run = h.run('play "harpsichord" "c4q"\nrepeat while the sound is not "done"\nend repeat\nput "ended" && the sound');
  const late = new Promise((_, no) => setTimeout(() => no(new Error("the loop never ended")), 3000));
  await Promise.race([run, late]);
  assert.deepEqual(ui.out, ["ended done"]);
});

test("custom property sets go through OpenXTalk's format and back", async () => {
  // PRP-16: a set stays a set, and an array in a property stays one value.
  const first = await host({}, new StackLibrary(new FakeStorage()));
  await first.h.run(`create stack "Oxt"
set the defaultStack to "Oxt"
create button "B"
set the uPlain of button 1 to "p"
set the uSet["k"] of button 1 to 5
put 7 into tA["x"]
set the uArr of button 1 to tA
save stack "Oxt" as "sets.oxtstack"
save stack "Oxt" as "sets.xtstack.html"`);
  const bytes = first.library.openBytes("sets.oxtstack");
  const look = `put replaceText(the customKeys of button 1, return, ",") && "[" & the customPropertySets of button 1 & "]" && the uSet["k"] of button 1 && the uArr["x"] of button 1`;
  const { h, ui } = await host({ file: { name: "sets.oxtstack", text: new TextDecoder().decode(bytes), bytes } });
  await h.run(`answer file "Pick a stack"
open stack it
${look}`);
  assert.deepEqual(ui.out, ["uarr,uplain [uset] 5 7"]);
  const again = await host({}, first.library);
  await again.h.run(`open stack "sets.xtstack.html"
${look}`);
  assert.deepEqual(again.ui.out, ["uarr,uplain [uset] 5 7"]);
});

test("a searchField saved in OpenXTalk's format is one again when opened", async () => {
  // OXT-33, OXT-34: a group in the file, with what it is as custom properties.
  const first = await host({}, new StackLibrary(new FakeStorage()));
  await first.h.run(`create stack "Oxt"
set the defaultStack to "Oxt"
create searchField "Find"
set the text of button "Find" to "Apple" & return & "Banana"
set the iconPath of button "Find" to "M0,0 L10,5 L0,10 Z"
set the rect of button "Find" to "20,20,200,46"
save stack "Oxt" as "find.oxtstack"`);
  const bytes = first.library.openBytes("find.oxtstack");
  const { h, ui } = await host({ file: { name: "find.oxtstack", text: new TextDecoder().decode(bytes), bytes } });
  await h.run(`answer file "Pick a stack"
open stack it
put the name of button 1 && the menuMode of button 1 && line 2 of the text of button 1
put the iconPath of button 1 & "[" & the customKeys of button 1 & "]" && the rect of button 1 && the number of controls`);
  assert.deepEqual(ui.out, ['searchField "Find" comboBox Banana', "M0,0 L10,5 L0,10 Z[] 20,20,200,46 1"]);
});

test("a binary OpenXTalk stack opens from the bytes the person picked", async () => {
  // OXT-5: the page hands the engine the file's bytes, not text, which
  // would spoil a binary stack.
  const bytes = new Uint8Array(
    await readFile(fileURLToPath(new URL("../crates/xt-stackfile/tests/oxt/button-color.oxtstack", import.meta.url))),
  );
  const { h, ui } = await host({ file: { name: "button-color.oxtstack", text: new TextDecoder().decode(bytes), bytes } });
  await h.run(`answer file "Pick a stack"
open stack it
put the short name of this stack && the backColor of button 1`);
  assert.deepEqual(ui.out, ["button-color 255,0,0"]);
});

test("the files lists the top of the page's file store", async () => {
  // FLD-1, FLD-2, VFS-1: the kept folders are there from the start.
  const { h, ui } = await host({ file: { name: "pick.txt", text: "p" } });
  await h.run(`answer file "Pick one"
put "w" into url "file:written.txt"
put "[" & the defaultFolder & "]"
put the files
put "[" & the folders & "]"
put item 1 to 2 of line 2 of the detailed files`);
  assert.deepEqual(ui.out, ["[]", "pick.txt\nwritten.txt", "[preferences\nsupport]", "written.txt,1"]);
});

test("a web address is fetched, within the browser's own rules", async () => {
  // URL-12 to URL-14: the page's fetch answers for the web library.
  const { h, ui } = await host({});
  const realFetch = globalThis.fetch;
  const asked = [];
  globalThis.fetch = async (url, options) => {
    if (url.includes("blocked")) throw new TypeError("Failed to fetch");
    asked.push([options.method, url, new TextDecoder().decode(options.body ?? new Uint8Array()), options.headers.get("x-a"), options.headers.get("content-type")]);
    return url.includes("none")
      ? new Response("no such page", { status: 404, statusText: "Not Found" })
      : new Response(`é at ${url}`, { status: 200 });
  };
  try {
    await h.run(`put textDecode(url "https://example.org/x.txt", "UTF-8")
set the httpHeaders to "X-A: 1"
post "a=1" to url "https://example.org/form"
put textDecode(it, "UTF-8")
get url "https://example.org/none"
put "[" & it & "]" && the result
get url "https://blocked.example"
put the result
get url "ftp://example.org/x"
put the result`);
  } finally {
    globalThis.fetch = realFetch;
  }
  assert.deepEqual(ui.out, [
    "é at https://example.org/x.txt",
    "é at https://example.org/form",
    "[] error 404 Not Found",
    "error https://blocked.example isn't reachable, or doesn't let pages read it (CORS)",
    "error A web page can't use ftp; the libreXTalk app and xt can",
  ]);
  assert.deepEqual(asked.slice(0, 2), [
    ["GET", "https://example.org/x.txt", "", null, null],
    ["POST", "https://example.org/form", "a=1", "1", "application/x-www-form-urlencoded"],
  ]);
});

test("do ... as javascript runs in the page and puts its value in the result", async () => {
  const { h, ui } = await host({});
  globalThis.xtTestValue = 20;
  await h.run(`do "xtTestValue + 1" as javascript
put the result
do "Promise.resolve({a: [1, 2]})" as js
put the result
try
  do "throw new Error('nope')" as javascript
catch e
  put e
end try
put the userLevel`);
  delete globalThis.xtTestValue;
  assert.deepEqual(ui.out.slice(0, 2), ["21", '{"a":[1,2]}']);
  assert.match(ui.out[2], /JavaScript error: nope/);
  // An educator's ceiling below 6 turns it off (ULV-3).
  h.setHostInfo({ maxUserLevel: "5" });
  await assert.rejects(h.run('do "1" as javascript'), /JavaScript commands need user level 6/);
});

test("the native IDE's Dictionary shows the page it carries (IDE-1, STA-19)", async () => {
  // The native IDE has no dictionary.html beside it: the page hands over
  // the copy it carries, and the browser part shows it as its htmlText.
  const { h, ui } = await host({});
  globalThis.xtDictionaryPage = () => "<p>Every word</p>";
  try {
    await h.run('xtShowDictionary\nput the url of browser "Page" of stack "Dictionary" & "|" & the htmlText of browser "Page" of stack "Dictionary"');
  } finally {
    delete globalThis.xtDictionaryPage;
  }
  assert.equal(ui.out.at(-1), "|<p>Every word</p>");
});

test("a part file written by a script can be loaded with start using file", async () => {
  const { h, ui } = await host({});
  await h.run(`put "part Badge extends button" & return & "end part" into url "file:badge.xtpart"
start using file "badge.xtpart"
create Badge "b"
put the name of Badge 1`);
  assert.deepEqual(ui.out, ['Badge "b"']);
});

/** The program around a native app's page: it answers from `does`. */
function fakeProgram(does, menus = "screen") {
  const page = { xtNativeApp: { key: "k", menus }, asked: [] };
  page.ipc = {
    postMessage(text) {
      const req = JSON.parse(text);
      page.asked.push(req);
      if (!req.id) return;
      const value = does[req.op]?.(req);
      const answer = value === undefined ? { ok: false, error: `Can't ${req.op}` } : { ok: true, value };
      queueMicrotask(() => page.xtNative.reply(req.id, answer));
    },
  };
  return page;
}

const LOADER = [
  'create button "L"',
  'set the script of button "L" to "on came a, b" & return & "put a && b && the number of chars of url a" & return & "end came" & return & "on start a" & return & "load url a with message came" & return & "end start"',
].join("\n");

/** Run scripts as the screen does: one at a time, and on when news comes. */
function oneByOne(h) {
  let queue = Promise.resolve();
  const enqueue = (job) => (queue = queue.then(job));
  h.onNews = () => enqueue(() => h.tick());
  return (script) => enqueue(() => h.run(script));
}

async function comes(check) {
  const end = Date.now() + 10_000;
  while (!check()) {
    assert.ok(Date.now() < end, "it never came");
    await new Promise((r) => setTimeout(r, 5));
  }
}

test("load url fetches in the background, and tells how far it is (URL-17 to URL-19)", async () => {
  const { h, ui, library } = await host();
  const run = oneByOne(h);
  const real = globalThis.fetch;
  let more;
  let stopped = false;
  globalThis.fetch = async (url, { signal }) => {
    signal?.addEventListener("abort", () => (stopped = true));
    if (url.endsWith("/none")) return new Response("nothing here", { status: 404, statusText: "Not Found" });
    const body = new ReadableStream({
      async start(c) {
        c.enqueue(new TextEncoder().encode("abc"));
        await new Promise((r) => (more = r));
        c.enqueue(new TextEncoder().encode("def"));
        c.close();
      },
    });
    return new Response(body, { headers: { "Content-Length": "6" } });
  };
  try {
    await run(`${LOADER}\nsend "start http://a.org/x" to button "L"`);
    await comes(() => more);
    await run('put URLStatus("http://a.org/x")');
    assert.deepEqual(ui.out, ["loading,3,6"]);
    more();
    await comes(() => ui.out.length > 1);
    assert.equal(ui.out[1], "http://a.org/x cached 6");
    // Into a file of the page's own.
    more = null;
    await run('libURLDownloadToFile "http://a.org/y", "got.txt"');
    await comes(() => more);
    more();
    await comes(() => library.written.has("got.txt"));
    await run('put URLStatus("http://a.org/y") && url "file:got.txt"');
    assert.equal(ui.out[2], "downloaded abcdef");
    await run('load url "http://a.org/none"\nwait until URLStatus("http://a.org/none") is "error" with messages\nput libURLErrorData("http://a.org/none")');
    await comes(() => ui.out.length > 3);
    assert.equal(ui.out[3], "error 404 Not Found\nnothing here");
    stopped = false;
    await run('load url "http://a.org/z"\nunload url "http://a.org/z"');
    assert.equal(stopped, true);
  } finally {
    globalThis.fetch = real;
  }
});

test("in a native app the app's curl loads in the background (URL-17)", async () => {
  const wire = (text) => `b${btoa(text)}`;
  const page = fakeProgram({
    webLoad: (r) => {
      page.xtNative.webProgress(r.id, 2, null);
      return wire("\n0\nbody");
    },
  });
  const { h, ui } = await host();
  h.native = NativeApp.find(page);
  const run = oneByOne(h);
  await run(`${LOADER}\nsend "start http://a.org/x" to button "L"`);
  await comes(() => ui.out.length);
  assert.deepEqual(ui.out, ["http://a.org/x cached 4"]);
  await run('load url "http://a.org/y"\nunload url "http://a.org/y"');
  const [load, stop] = page.asked.slice(-2);
  assert.deepEqual([load.op, stop.op, stop.load], ["webLoad", "webStop", String(load.id)]);
});

test("in a native app, dialogs and files are the system's (STA-5)", async () => {
  const disk = new Map([["/docs/a.txt", btoa("Hello")]]);
  const page = fakeProgram({
    dialog: () => "/docs/a.txt",
    read: (r) => disk.get(r.path),
    write: (r) => (disk.set(r.path, r.data), null),
    save: (r) => (disk.set(r.path, r.data), null),
    list: () => ["a.txt"],
  });
  const { h, ui } = await host();
  h.native = NativeApp.find(page);
  assert.equal(page.xtNativeApp, undefined, "the key is taken out of the page");
  assert.equal(NativeApp.find(page), null);
  await h.run(`
answer file "Which?" of type "TEXT"
put it
put url ("file:" & it)
put "Bye" into url "file:/docs/b.txt"
put "page" into url "file:plain.txt"
put url "file:plain.txt"
put files("/docs")
create stack "Saved"
save stack "Saved" as "/docs/Saved.xtstack.html"
open stack "/docs/Saved.xtstack.html"
`);
  assert.deepEqual(ui.out, ["/docs/a.txt", "Hello", "page", "a.txt"]);
  assert.equal(atob(disk.get("/docs/b.txt")), "Bye");
  assert.match(atob(disk.get("/docs/Saved.xtstack.html")), /Saved/);
  assert.ok(!disk.has("plain.txt"), "a plain name stays in the page");
  assert.deepEqual(page.asked[0], {
    key: "k", id: 1, op: "dialog", form: "answer file", prompt: "Which?", default: "", types: ["txt"],
  });
  await assert.rejects(h.run('get url "file:/docs/none.txt"\nput the result\nopen stack "/docs/none.txt"'), /Can't read/);
});

test("a relative path is found in the default folder, then the stack's, on the disk or in the page (MED-10)", async () => {
  const disk = new Map([["/stacks/logo.png", btoa("beside")]]);
  const page = fakeProgram({ read: (r) => disk.get(r.path), write: (r) => (disk.set(r.path, r.data), null) });
  const app = NativeApp.find(page);
  const { h } = await host();
  const library = h.library;
  const bytes = async (url) => (await fetch(await url)).text();
  const both = "/work/logo.png\n/stacks/logo.png";
  // Not in the default folder, so the one beside the stack; asked once.
  const found = linkedUrl(app, library, "logo.png", both);
  assert.equal(await bytes(found), "beside");
  assert.equal(linkedUrl(app, library, "logo.png", both), found);
  // Written in the default folder, that one is first.
  await app.write("/work/logo.png", new TextEncoder().encode("work"), false);
  assert.equal(await bytes(linkedUrl(app, library, "logo.png", both)), "work");
  // Nowhere on the disk: the page's own store, else the name as it is, and
  // looked for again the next time.
  assert.equal(await linkedUrl(app, library, "new.png", "/work/new.png"), "new.png");
  disk.set("/work/new.png", btoa("new"));
  assert.equal(await bytes(linkedUrl(app, library, "new.png", "/work/new.png")), "new");
  library.writeFile("/mine.png", new TextEncoder().encode("mine"), false);
  assert.equal(await bytes(linkedUrl(app, library, "mine.png", "/xtVFS/mine.png\n/stacks/mine.png")), "mine");
  // In a browser there is no disk; a web address is never looked for.
  assert.equal(await bytes(linkedUrl(null, library, "mine.png", "/none/mine.png")), "mine");
  assert.equal(linkedUrl(app, library, "https://example.com/a.png"), "https://example.com/a.png");
  assert.equal(await bytes(linkedUrl(app, library, "/stacks/logo.png")), "beside");
});

test("in a native app, a linked clip beside its stack plays (MED-10)", async () => {
  // Each read is a wait: the default folder first, then the stack's.
  const page = fakeProgram({
    exists: (r) => r.path === "/work",
    read: (r) => (r.path === "/stacks/ding.mp3" ? btoa("ID3 ding") : undefined),
  });
  const { h, ui } = await host();
  const heard = [];
  ui.play = (sound) => heard.push(sound.name);
  h.native = NativeApp.find(page);
  await h.run(`
set the filename of this stack to "/stacks/S.xtstack.html"
set the defaultFolder to "/work"
create audioClip "Ding"
set the filename of audioClip "Ding" to "ding.mp3"
play audioClip "Ding"
put "[" & the result & "]"
set the filename of audioClip "Ding" to "gone.mp3"
play audioClip "Ding"
put the result`);
  assert.deepEqual(heard, ["Ding"]);
  assert.equal(ui.out[0], "[]");
  assert.match(ui.out[1], /Can't read/);
  assert.deepEqual(
    page.asked.filter((r) => r.op === "read").map((r) => r.path),
    ["/work/ding.mp3", "/stacks/ding.mp3", "/work/gone.mp3", "/stacks/gone.mp3"],
  );
});

test("in a native app, shell commands run in the app while allowed (SHL-1, SHL-2)", async () => {
  const page = fakeProgram({
    shell: (r) => `0\nran ${r.command}\n`,
    allowShell: (r) => r.on === "true",
  });
  const { h, ui } = await host();
  h.native = NativeApp.find(page);
  // Off at first: the engine refuses, and the app isn't asked.
  await assert.rejects(h.run('put shell("ls")'), /does not allow shell/);
  assert.deepEqual(page.asked.filter((r) => r.op === "shell"), []);
  // On, as File > Allow Shell Commands does.
  assert.equal(await h.native.allowShell(true), true);
  h.setHostInfo({ allowShell: String(h.native.shellAllowed) });
  await h.run('put shell("ls -l") & "|" & the result');
  assert.deepEqual(ui.out, ["ran ls -l\n|0"]);
  assert.deepEqual(page.asked.at(-1), { key: "k", id: 2, op: "shell", command: "ls -l", shell: "shell", environment: "" });
  // ENV-2: what scripts set goes along.
  await h.run('put "/my/bin" into $PATH\nget shell("ls")');
  assert.equal(page.asked.at(-1).environment, "PATH=/my/bin");
  // SHL-3: `do ... as <shell>`, its output in it.
  await h.run('do "pwd" as bash\nput it & "|" & the result');
  assert.equal(ui.out.at(-1), "ran pwd\n|0");
  assert.equal(page.asked.at(-1).shell, "bash");
});

test("in a native app, databases are the app's (FGN-1, DB-1)", async () => {
  // The values cross in base64; 1 is `tMQ==`.
  const answers = { openDatabase: "tMQ==", dataFromQuery: "tQWRh", closeDatabase: `e${btoa("revdberr,no")}` };
  const page = fakeProgram({ foreign: (r) => answers[r.name] });
  const { h, ui } = await host();
  h.native = NativeApp.find(page);
  await h.run('put openDatabase("sqlite", ":memory:") into d\nput "x" into v\nput d && dataFromQuery(,,d,"select :1", "v")');
  assert.deepEqual(ui.out, ["1 Ada"]);
  // The variable's value goes, not its name; nothing but text.
  const { op, library, name, args } = page.asked.at(-1);
  assert.deepEqual([op, library, name], ["foreign", "database", "dataFromQuery"]);
  assert.equal(args.split(",").at(-1), `t${btoa("x")}`);
  // An error stops the script, and `try` catches it.
  await h.run("try\ncloseDatabase 9\ncatch e\nput e\nend try");
  assert.equal(ui.out.at(-1), "revdberr,no");
});

test("speak uses the browser's voices (TTS-1 to TTS-4)", async () => {
  const said = [];
  const voices = [
    { name: "Samantha", lang: "en-US" },
    { name: "Eddy (English (US))", lang: "en-US" },
    { name: "Amélie", lang: "fr-CA" },
  ];
  const synth = {
    speaking: false,
    pending: false,
    getVoices: () => voices,
    speak(u) {
      said.push(u);
      this.speaking = true;
    },
    cancel() {
      this.speaking = false;
    },
  };
  class Utterance {
    constructor(text) {
      this.text = text;
    }
  }
  const { h, ui } = await host();
  // A browser that can't speak: the result says so, and nothing stops.
  await h.run('speak "x"\nput the result\nput isSpeaking() & "|" & speechVoices() & "|"');
  assert.deepEqual(ui.out.splice(0), ["Text to speech isn't available in this browser", "false||"]);
  h.speech = PageSpeech.find({ speechSynthesis: synth, SpeechSynthesisUtterance: Utterance });
  await h.run(`speak "Hé" && "you"
    put isSpeaking()
    stopSpeech
    put revIsSpeaking()
    put speechVoices()
    put speechVoices("female")
    speak "a" with voice "eddy"
    speak "b" with female voice
    setSpeechVoice "Amélie"
    setSpeechSpeed 90
    setSpeechPitch 84
    setSpeechVolume 50
    put getSpeechVolume()
    revSpeak "c"
    setSpeechVoice "nobody"
    speak "d"
    try
      setSpeechSpeed "fast"
    catch e
      put e
    end try`);
  assert.deepEqual(ui.out, [
    "true",
    "false",
    "Samantha\nEddy (English (US))\nAmélie",
    "Samantha",
    "50",
    'setSpeechSpeed: "fast" is not a number',
  ]);
  assert.deepEqual(
    said.map((u) => [u.text, u.voice?.name, u.rate, u.pitch, u.volume]),
    [
      ["Hé you", undefined, undefined, undefined, 1],
      ["a", "Eddy (English (US))", undefined, undefined, 1],
      ["b", "Samantha", undefined, undefined, 1],
      ["c", "Amélie", 0.5, 2, 0.5],
      ["d", undefined, 0.5, 2, 0.5],
    ],
  );
  assert.equal(PageSpeech.find({}), null);
});

test("in a native app on macOS, answer and ask are the system's alerts (STA-20)", async () => {
  const page = fakeProgram({ alert: (r) => (r.field === undefined ? 1 : `${r.field}!`) });
  page.xtNativeApp.alerts = true;
  const { h, ui } = await host();
  h.native = NativeApp.find(page);
  await h.run('answer "Sure?" with "Yes" or "No"\nput it\nask "Name?" with "Ann"\nput it');
  assert.deepEqual(ui.out, ["No", "Ann!"]);
  assert.deepEqual(ui.seen, [], "the page showed no dialog");
  assert.deepEqual(
    page.asked.map(({ op, prompt, buttons, field }) => [op, prompt, buttons, field]),
    [
      ["alert", "Sure?", ["Yes", "No"], undefined],
      ["alert", "Name?", undefined, "Ann"],
    ],
  );
  // DLG-5: the system shows its own picture, so it gets the word.
  page.asked.length = 0;
  await h.run('answer error "No"\nanswer "Yes"\nask question "Who?"');
  assert.deepEqual(page.asked.map((r) => r.kind), ["error", undefined, "question"]);
  // An app that can't show one: the page's dialog.
  const other = fakeProgram({});
  other.xtNativeApp.alerts = true;
  const second = await host({ answer: 0 });
  second.h.native = NativeApp.find(other);
  await second.h.run('answer "Hi"\nput it');
  assert.deepEqual(second.ui.seen, [["answer", "Hi", ["OK"]]]);
});

test("a native app shows the front stack's menus (STA-6)", async () => {
  const page = fakeProgram({});
  const app = NativeApp.find(page);
  const menu = (ref, name) => ({ ref, props: { name }, menu: { 1: { label: "Go", enabled: "true", line: "1", depth: "0" } } });
  const own = { ref: "stack id 1", rect: "0,0,9,9", menubar: { 1: menu("button id 2", "File") } };
  const other = { ref: "stack id 3", rect: "0,0,9,9", top: "true" };
  const menus = (front) => systemMenus({ windows: { 1: own, 2: { ...other, ...front } } }, "stack id 1");
  const titles = (front) => menus(front).map((m) => [m.title, m.enabled]);
  assert.deepEqual(titles({ menubar: { 1: menu("button id 4", "Tools") } }), [["Tools", true]]);
  assert.deepEqual(titles({}), [["File", true]], "or the app's own");
  assert.deepEqual(titles({ mode: "modal" }), [["File", false]], "not usable behind a modal window");
  // While developing, the development environment's menus (the
  // defaultMenubar) stay in front of a stack's own (STA-18).
  const ide = { 1: menu("button id 9", "Tools") };
  const developing = (front) =>
    systemMenus({ menubar: ide, windows: { 2: { ...other, ...front } } }, null, true).map((m) => m.title);
  assert.deepEqual(developing({ menubar: { 1: menu("button id 4", "Game") } }), ["Tools"]);
  assert.deepEqual(
    systemMenus({ menubar: ide, windows: { 2: { ...other, menubar: { 1: menu("button id 4", "Game") } } } }, null).map((m) => m.title),
    ["Game"],
    "a player shows the front stack's",
  );
  // Sent when they change, and again after a choice.
  const view = { windows: { 1: { ...own, top: "true" } } };
  app.showMenus(view, "stack id 1");
  app.showMenus(view, "stack id 1");
  assert.equal(page.asked.length, 1);
  let chosen;
  app.onMenu = (...choice) => (chosen = choice);
  page.xtNative.menu("button id 2", "1");
  assert.deepEqual(chosen, ["button id 2", "1"]);
  app.showMenus(view, "stack id 1");
  assert.equal(page.asked.length, 2);
  // The page doesn't draw what the system shows.
  const drawn = withoutNativeFrame(view, null, true);
  assert.equal(drawn.windows[1].menubar, undefined);
  assert.ok(view.windows[1].menubar);
});

test("the page's file store has folders, as a disk does", async () => {
  // VFS-1: create folder (with the folders above it), there is a folder,
  // the files and the folders of one, delete folder only when empty, and
  // no file in a folder that isn't there.
  const { h, ui } = await host({});
  await h.run(`put there is a folder "/docs" & "|" & there is a folder "/support"
create folder "/docs/notes"
put there is a folder "/docs" & "|" & there is a folder "/docs/notes"
put "hi" into url "file:/docs/notes/a.txt"
put there is a file "/docs/notes/a.txt" & "|" & there is a file "/docs/notes/b.txt"
set the defaultFolder to "/docs"
put the result & "|" & the folders
set the defaultFolder to "/docs/notes"
put the files
delete folder "/docs/notes"
put the result
delete file "/docs/notes/a.txt"
delete folder "/docs/notes"
put the result & "|" & there is a folder "/docs/notes"
put "x" into url "file:/nowhere/b.txt"
put the result
set the defaultFolder to "/nowhere"
put the result`);
  assert.deepEqual(ui.out, [
    "false|true",
    "true|true",
    "true|false",
    "|notes",
    "a.txt",
    "can't delete that file",
    "|false",
    "can't open file",
    "can't open directory",
  ]);
});

test("rename moves files and folders in the page's store (SYS-2)", async () => {
  // Over a file already there, as on macOS and Linux; a folder with all in
  // it; what the browser's storage keeps moves too.
  const { h, ui, library } = await host({});
  const kept = new Map();
  library.storage = {
    getItem: (k) => kept.get(k) ?? null,
    setItem: (k, v) => void kept.set(k, v),
    removeItem: (k) => void kept.delete(k),
    key: (i) => [...kept.keys()][i],
    get length() {
      return kept.size;
    },
  };
  await h.run(`put "A" into url "file:/a.txt"
put "B" into url "file:/b.txt"
rename file "/a.txt" to "/b.txt"
put the result & "|" & url "file:/b.txt" & "|" & there is a file "/a.txt"
rename "/b.txt" to "/b.txt"
put the result & "|" & there is a file "/b.txt"
rename file "/none" to "/x"
put the result
rename file "/b.txt" to "/nowhere/b.txt"
put the result
create folder "/docs/in"
rename file "/b.txt" to "/docs/in/b.txt"
create folder "/preferences/mine"
rename folder "/docs/in" to "/preferences/mine"
put the result & "|" & url "file:/preferences/mine/b.txt" & "|" & there is a folder "/docs/in"
rename folder "/docs" to "/preferences/mine"
put the result
rename folder "/preferences" to "/p"
put the result
rename folder "/preferences/mine" to "/preferences/mine/deeper"
put the result
rename file "/preferences/mine/b.txt" to "/docs"
put the result`);
  const no = "can't rename file";
  assert.deepEqual(ui.out, ["|A|false", "|true", no, no, "|A|false", no, no, no, no]);
  // The kept folder's file is in the storage; moved out, it no longer is.
  const file = () => [...kept.keys()].filter((k) => k.endsWith("b.txt"));
  assert.equal(file().length, 1);
  await h.run('rename folder "/preferences/mine" to "/out"');
  // (It stays kept, so that a rename never makes a file last less long.)
  assert.deepEqual(file().map((k) => k.endsWith("/out/b.txt")), [true]);
  assert.equal(library.exists("/preferences/mine", true), false);
  // A saved stack moves as well.
  library.save("Game", "<html>");
  library.renamePath("Game", "/out/Game 2");
  assert.equal(library.open("/out/Game 2"), "<html>");
  assert.equal(library.exists("Game"), false);
});

test("facts about the system: empty in a browser, the app's in a native app (SYS-3)", async () => {
  const src = `put "[" & the hostName & the volumes & the machine & the processID & the diskSpace & "]"
put the number of elements of the commandArguments && commandArguments(2)
rename file "/disk/a" to "/disk/b"
put the result
rename file "/disk/a" to "/xtVFS/b"
put the result`;
  const { h, ui } = await host();
  await h.run(src);
  await h.run("put (there is a file the tempName) && (the tempName <> tempName())");
  assert.deepEqual(ui.out, ["[]", "0 ", "can't rename file", "can't rename file", "false true"]);
  const page = fakeProgram({
    systemFact: (r) => (r.what === "commandArguments" ? "one\0two" : `<${r.what}>`),
    renamePath: () => null,
  });
  const app = await host();
  app.h.native = NativeApp.find(page);
  app.h.setHostInfo({ currentFolder: "/xtVFS", "folder.xtvfs": "/xtVFS" });
  await app.h.run(src);
  // The page's store, the defaultFolder here, is no disk with free space.
  assert.deepEqual(app.ui.out, ["[<hostName><volumes><machine><processID>]", "2 two", "", "can't rename file"]);
  // ENV-5: the app looks for a program; a web page has none.
  await app.h.run('put "/a:/b" into $PATH\nput appPath("git")');
  assert.equal(app.ui.out.at(-1), "<applicationPath>");
  assert.equal(page.asked.at(-1).folder, "git\0/a:/b\0");
  await h.run('put "[" & appPath("git") & appPath() & "]"');
  assert.equal(ui.out.at(-1), "[]");
  const asked = page.asked.filter((r) => r.op === "renamePath");
  assert.deepEqual(asked.map((r) => [r.path, r.to]), [["/disk/a", "/disk/b"]]);
});

test("play with an instrument uses the app's synthesizer, else our own voices (PLY-15)", async () => {
  // In a browser: no synthesizer, so the nearest voice plays.
  const web = await host();
  const heard = [];
  web.ui.play = (sound) => heard.push(sound.name);
  await web.h.run('play "c4q" with instrument "Pan Flute"\nput the sound\nput the defaultSoundBank\nput soundBanks()');
  assert.deepEqual([heard, web.ui.out], [["flute"], ["flute", "internal", "internal"]]);
  // In the app: it plays, `the sound` says so until it ends, and a stop
  // reaches the app before the next music does.
  const asked = [];
  const { h, ui } = await host();
  h.native = {
    foreign: async (library, name) => {
      asked.push(name);
      if (name === "xtStopMIDI") await new Promise((r) => setTimeout(r, 20));
      if (name.startsWith("xtPlay")) asked.push("playing");
      return name.startsWith("xtPlay") ? `t${btoa("0.05")}` : "t";
    },
  };
  h.setHostInfo({ defaultSoundBank: "/banks/gm.dls", midiPlayer: "AVMIDIPlayer" });
  await h.run('play "c4q" with instrument 25\nput the sound\nput the defaultSoundBank\nplay "e" with instrument 25');
  assert.deepEqual(ui.out.splice(0), ["MIDI", "/banks/gm.dls"]);
  assert.deepEqual(asked, ["xtPlayMIDI", "playing", "xtStopMIDI", "xtPlayMIDI", "playing"]);
  await new Promise((r) => setTimeout(r, 120));
  await h.run("put the sound");
  assert.deepEqual(ui.out, ["done"]);
});

/** A synthesizer that only writes down what it is sent. */
function paperSynth() {
  const context = { currentTime: 0, state: "running" };
  const sent = [];
  return { sent, context, getAudioContext: () => context, reset() {}, allSoundOff() {}, send: (message, at) => sent.push([at, ...message]) };
}

test("MIDI files are read with their exact times (SBK-14)", async () => {
  const { h, ui } = await host();
  await h.run('put base64Encode(playSentenceToMIDIData("c4q e (g c5)h", 90, "Flute"))');
  const bytes = Uint8Array.from(atob(ui.out[0].replace(/\s/g, "")), (c) => c.charCodeAt(0));
  const music = readMidi(bytes);
  // Four beats, 90 a minute, which rounding the tempo would lose.
  assert.ok(Math.abs(music.seconds - 4 / 1.5) < 0.0001, String(music.seconds));
  const notes = music.messages.filter((m) => (m.message[0] & 0xf0) === 0x90 && m.message[2] > 0);
  assert.deepEqual(notes.map((n) => [n.message[1], n.at.toFixed(3)]), [[60, "0.000"], [64, "0.667"], [67, "1.333"], [72, "1.333"]]);
  assert.ok(music.messages.some((m) => m.message[0] === 0xc0 && m.message[1] === 73));
  assert.equal(readMidi(new TextEncoder().encode("not a MIDI file at all")), null);
  // Two tracks play together, with running status, and a tempo change.
  const track = (...b) => [0x4d, 0x54, 0x72, 0x6b, 0, 0, 0, b.length, ...b];
  const two = [0x4d, 0x54, 0x68, 0x64, 0, 0, 0, 6, 0, 1, 0, 2, 0, 96,
    ...track(0, 0xff, 0x51, 3, 0x0f, 0x42, 0x40, 0, 0x90, 60, 100, 96, 60, 0, 0, 0xff, 0x2f, 0),
    ...track(48, 0x91, 64, 100, 0, 0xff, 0x2f, 0)];
  const read = readMidi(Uint8Array.from(two));
  assert.deepEqual([read.seconds, read.messages], [1, [{ at: 0, message: [0x90, 60, 100] }, { at: 0.5, message: [0x91, 64, 100] }, { at: 1, message: [0x90, 60, 0] }]]);
});

test("the page's own synthesizer plays instruments (SBK-14)", async (t) => {
  t.mock.timers.enable({ apis: ["setInterval"] });
  const { h, ui } = await host();
  const synth = paperSynth();
  h.startMusic = async () => new PageMusic(synth);
  const played = [];
  ui.play = (sound) => played.push(sound.name);
  await h.run('play "c4q e g c5 c4 e g c5" with instrument "Flute"\nput the sound && the defaultSoundBank');
  assert.deepEqual([ui.out.splice(0), played], [["MIDI internal"], []]);
  const heard = () => synth.sent.filter((m) => (m[1] & 0xf0) === 0x90 && m[3] > 0).length;
  // Only what is soon to be heard has been sent; the rest follows.
  assert.equal(heard(), 3);
  synth.context.currentTime = 1;
  t.mock.timers.tick(200);
  assert.equal(heard(), 5);
  // A stop ends it: nothing more is sent.
  await h.run('play stop\nput the sound');
  synth.context.currentTime = 9;
  t.mock.timers.tick(1000);
  assert.deepEqual([heard(), ui.out.splice(0)], [5, ["done"]]);
  // Looping goes round again.
  synth.sent.length = 0;
  await h.run('play "c4q" with instrument 1 looping');
  synth.context.currentTime = 11;
  t.mock.timers.tick(200);
  assert.ok(heard() >= 5, String(heard()));
  await h.run("play stop");
});

/** An AudioContext that only keeps the pieces it is given. */
function paperContext() {
  const context = {
    currentTime: 0, state: "running", sampleRate: 44100, destination: {}, pieces: [],
    createBuffer: (_, length) => ({ length, ears: [], copyToChannel(samples, ear) { this.ears[ear] = samples; } }),
  };
  context.createBufferSource = () => {
    const piece = { connect() {}, stop() { piece.stopped = true; }, start(at) { piece.at = at; context.pieces.push(piece); } };
    return piece;
  };
  return context;
}

test("a sound bank in the page's files plays (SBK-2, SBK-14)", async (t) => {
  const module = await readFile(new URL("../target/wasm32-unknown-unknown/wasm-release/xt_synth.wasm", import.meta.url)).catch(() => null);
  if (!module) return t.skip("xt-synth isn't built for the page");
  t.mock.timers.enable({ apis: ["setInterval"] });
  const { h, ui } = await host();
  const context = paperContext();
  const { instance } = await WebAssembly.instantiate(module, {});
  h.startBankMusic = async () => new BankMusic(instance.exports, context);
  const bank = new Uint8Array(await readFile(new URL("../crates/xt-synth/tests/sine.sf2", import.meta.url)));
  h.library.writeFile("/sine.sf2", bank, false);
  await h.run('play "a4h a5h" from soundBank "/sine.sf2" with instrument 1\nput the sound');
  assert.deepEqual(ui.out.splice(0), ["MIDI"]);
  // Only what is soon to be heard is made; the pieces follow each other.
  const { pieces } = context;
  assert.equal(pieces.length, 5);
  for (let i = 1; i < 5; i += 1) assert.ok(Math.abs(pieces[i].at - pieces[i - 1].at - 0.25) < 1e-6);
  const pitch = (piece) => {
    const s = piece.buffer.ears[0];
    return s.reduce((ups, x, i) => ups + (i > 0 && s[i - 1] < 0 && x >= 0 ? 1 : 0), 0) * 4;
  };
  assert.ok(Math.abs(pitch(pieces[1]) - 440) <= 8, String(pitch(pieces[1])));
  for (let at = 1; at <= 12; at += 1) {
    context.currentTime = at;
    t.mock.timers.tick(200);
  }
  assert.ok(Math.abs(pitch(pieces[5]) - 880) <= 8, String(pitch(pieces[5])));
  // Two seconds and the notes' ringing, and no more.
  assert.equal(pieces.length, 24);
  // The defaultSoundBank, looping; a stop ends it.
  pieces.length = 0;
  await h.run('set the defaultSoundBank to "/sine.sf2"\nplay "a4q" with instrument 1 looping');
  context.currentTime = 14;
  t.mock.timers.tick(200);
  context.currentTime = 15;
  t.mock.timers.tick(200);
  const made = pieces.length;
  assert.ok(made > 8 && pitch(pieces[made - 2]) > 400, String(made));
  await h.run("play stop");
  assert.ok(pieces.at(-1).stopped);
  context.currentTime = 20;
  t.mock.timers.tick(1000);
  assert.equal(pieces.length, made);
  // No such bank, and what isn't one, are said.
  h.library.writeFile("/bad.sf2", new TextEncoder().encode("nothing"), false);
  for (const [path, why] of [["/none.sf2", /no sound bank/], ["/bad.sf2", /not a SoundFont 2/]]) {
    await h.run(`try\nplay "a4q" from soundBank "${path}" with instrument 1\ncatch e\nput e\nend try`);
    assert.match(ui.out.splice(0).join(" "), why);
  }
  assert.ok(usesSoundBanks('play "c" from soundBank tBank') && usesSoundBanks("SET the defaultsoundbank TO x"));
  assert.ok(!usesSoundBanks('play "c4q" with instrument 5'));
});

test("a standalone knows a stack that plays instruments (SBK-14)", () => {
  for (const text of ['play "c" with instrument 5', "PLAYPMD_FluidSynth x", 'play "c" on channel 3', "from soundBank b"]) assert.ok(usesInstruments(text), text);
  for (const text of ['play "flute" "c4q"', "the instrument with a name", "play stop"]) assert.ok(!usesInstruments(text), text);
});

test("in a native app, the page's own files are the folder /xtVFS (VFS-2)", async () => {
  // Relative paths start there; full paths are the disk; set the
  // defaultFolder to switch between them.
  const disk = new Map([["/docs/a.txt", btoa("disk")]]);
  const page = fakeProgram({
    read: (r) => disk.get(r.path),
    exists: (r) => (r.folder === true ? r.path === "/docs" : disk.has(r.path)),
    list: () => ["a.txt"],
  });
  const { h, ui, library } = await host();
  h.native = NativeApp.find(page);
  h.setHostInfo({ currentFolder: "/xtVFS", "folder.xtvfs": "/xtVFS" });
  library.addPicked("pick.txt", "picked");
  await h.run(`put specialFolderPath("xtVFS") & "|" & the defaultFolder
put "page" into url "file:plain.txt"
put url "file:/xtVFS/plain.txt" & "|" & url "file:pick.txt"
put there is a folder "/xtVFS" & "|" & there is a file "/xtVFS/pick.txt"
put the files
set the defaultFolder to "/docs"
put the result & "|" & the files & "|" & url "file:a.txt"
set the defaultFolder to specialFolderPath("xtVFS")
put the defaultFolder`);
  assert.deepEqual(ui.out, [
    "/xtVFS|/xtVFS",
    "page|picked",
    "true|true",
    "pick.txt\nplain.txt",
    "|a.txt|disk",
    "/xtVFS",
  ]);
  assert.ok(!disk.has("/xtVFS/plain.txt"), "the page's files stay in the page");
});

test("images are exported to the page's files and imported again", async () => {
  // IMG-5, IMG-6: through the page's own file store, whose answers come
  // later; a file that isn't there is an error.
  const { h, ui } = await host({});
  await h.run(`create image "Pic"
set the rect of image "Pic" to 0,0,3,2
set the imageData of image "Pic" to numToByte(0) & numToByte(200) & numToByte(30) & numToByte(7)
export image "Pic" to file "pic.ppm"
import paint from file "pic.ppm"
put the short name of it && the width of it && the height of it && byteToNum(byte 2 of the imageData of it)
export image "Pic" to tData as BMP
put char 1 to 2 of tData && the length of tData
try
  import paint from file "none.png"
catch tError
  put tError
end try`);
  assert.deepEqual(ui.out, ["pic.ppm 3 2 200", "BM 78", 'import: can\'t open file "none.png"']);
});

test("QuickDraw pictures open as images and are shown as PNG", async () => {
  // IMG-22: a .pict file (its 512-byte header, then a version 1 picture of
  // 10 by 10 with a black square and a line of text) is imported, kept as
  // PNG, and put into an image, kept whole; both are shown.
  const { h, ui } = await host({});
  await h.run(`repeat 512
  put numToByte(0) after tPict
end repeat
repeat for each item tByte in "0,0,0,0,0,0,0,10,0,10,17,1,49,0,0,0,0,0,5,0,5,40,0,8,0,2,2,72,105,255"
  put numToByte(tByte) after tPict
end repeat
put tPict into url "binfile:square.pict"
import paint from file "square.pict"
put the short name of it && the width of it && the height of it && char 2 to 4 of the text of it
create image "Kept"
put url "binfile:square.pict" into image "Kept"
put the number of bytes of the text of image "Kept"
try
  put "x" after image "Kept"
catch tError
  put tError
end try`);
  assert.deepEqual(ui.out, ["square.pict 10 10 PNG", "542", "A picture can only be put into an image, not before or after it"]);
  const shown = [];
  const walk = (v) => {
    if (!v || typeof v !== "object") return;
    if (v.props?.name === "Kept" && v.src) shown.push(v.src);
    for (const x of Object.values(v)) walk(x);
  };
  walk(h.view());
  assert.ok(shown.length > 0, "the image kept as PICT is shown");
  for (const src of shown) assert.match(src, /^data:image\/png;base64,/);
});

test("the paint tools use the pack's brushes, and images", async () => {
  // PNT-23: MetaCard's brush 2 covers 19 by 19 pixels about its hot spot;
  // an image is a brush about its middle; a number that is neither paints
  // as brush 8.
  const { h, ui } = await host({});
  h.engine.addPictures(await readFile(fileURLToPath(new URL("./pictures/metacard.tsv", import.meta.url)), "utf8"));
  await h.run(`repeat 40 times -- so the image's id is past the built-in brushes'
  create button "B"
  delete button "B"
end repeat
create image "Dot"
set the rect of image "Dot" to 200,0,204,2
repeat 8 times
  put numToByte(255) & numToByte(9) & numToByte(9) & numToByte(9) after tDot
end repeat
set the imageData of image "Dot" to tDot
create image "I"
set the rect of image "I" to 0,0,100,100
set the brushColor to "red"
repeat for each item tBrush in ("2," & the id of image "Dot" & ",7777")
  set the text of image "I" to empty
  set the brush to tBrush
  choose brush tool
  drag from 50,50 to 50,50
  choose browse tool
  put the imageData of image "I" into tData
  put 999 into tLeft
  put 999 into tTop
  put -1 into tRight
  put -1 into tBottom
  repeat with y = 30 to 70
    repeat with x = 30 to 70
      if byteToNum(byte (y * 100 + x) * 4 + 2 of tData) is 255 and byteToNum(byte (y * 100 + x) * 4 + 3 of tData) is 0 then
        put min(tLeft, x) into tLeft
        put min(tTop, y) into tTop
        put max(tRight, x) into tRight
        put max(tBottom, y) into tBottom
      end if
    end repeat
  end repeat
  put tLeft,tTop,tRight,tBottom
end repeat`);
  assert.deepEqual(ui.out, ["41,41,59,59", "49,50,52,51", "48,47,54,53"]);
});

test("images are exported as GIF and JPEG, with a palette, and read back", async () => {
  // IMG-5, IMG-12: the syntax OpenXTalk's "export with palette" has.
  const { h, ui } = await host({});
  await h.run(`create image "Pic"
set the rect of image "Pic" to 0,0,16,8
repeat with i = 1 to 128
  put numToByte(0) & numToByte(i) & numToByte(255 - i) & numToByte(0) after tData
end repeat
set the imageData of image "Pic" to tData
export image "Pic" to file "pic.gif" as GIF
import paint from file "pic.gif"
put the width of it && (the imageData of it is tData)
export image "Pic" to file "pic.jpg" as JPEG
import paint from file "pic.jpg"
put the height of it && (abs(byteToNum(byte 2 of the imageData of it) - 1) < 5)
set the JPEGQuality to 10
export image "Pic" to tSmall as JPEG
put length(tSmall) < length(url "binfile:pic.jpg")
put "red" & return & "0,255,0" into tColors
repeat with i = 1 to 5
  if i is 1 then export image "Pic" to tFile as GIF with palette tColors
  if i is 2 then export image "Pic" to tFile as PNG with standard palette
  if i is 3 then export image "Pic" to tFile as PNG with optimized palette
  if i is 4 then export image "Pic" to tFile as GIF with 2 * 2 color optimized palette
  if i is 5 then export image "Pic" to tFile as GIF with 16 color palette
  create image "Back"
  set the rect of image "Back" to 0,0,16,8
  set the text of image "Back" to tFile
  put empty into tSeen
  repeat with j = 0 to 127
    put true into tSeen[byteToNum(byte j * 4 + 2 of the imageData of image "Back") & "," & byteToNum(byte j * 4 + 4 of the imageData of image "Back")]
  end repeat
  put the number of lines of the keys of tSeen into item i of tCounts
  delete image "Back"
end repeat
put item 1 of tCounts && item 3 to 5 of tCounts
try
  export image "Pic" to tFile as JPEG with standard palette
catch tError
  put tError
end try`);
  assert.deepEqual(ui.out, [
    "16 true",
    "8 true",
    "true",
    "2 128,4,16",
    "export: only PNG and GIF pictures have a palette",
  ]);
});

// Red, green, and blue, 2 by 2, a fifth of a second each; made by hand.
const MOVING_GIF = "R0lGODlhAgACAIEAAP8AAAD/AAAA/wAAACH5BAQUAAAALAAAAAACAAIAAAIEBEEQBQAh+QQEFAAAACwAAAAAAgACAAACBAzDMAUAIfkEBBQAAAAsAAAAAAIAAgAAAgQURVEFADs=";

test("a GIF's frames: which one, how many, and how they repeat", async () => {
  // IMG-15, as observed in OXT-Beyond 2026-12-19: any GIF goes on until a
  // script says otherwise; a frame past either end is that end.
  const { h, ui } = await host({});
  await h.run(`create image "Car"
set the rect of image "Car" to 0,0,2,2
put the frameCount of image "Car" && the currentFrame of image "Car" && the repeatCount of image "Car"
set the currentFrame of image "Car" to 5
put the currentFrame of image "Car"
set the text of image "Car" to base64Decode("${MOVING_GIF}")
put the frameCount of image "Car" && the currentFrame of image "Car" && the repeatCount of image "Car" && the palindromeFrames of image "Car"
set the repeatCount of image "Car" to 0
repeat for each item f in "2,3,4,0,-1,2.6"
  set the currentFrame of image "Car" to f
  put the imageData of image "Car" into tData
  put the currentFrame of image "Car" && byteToNum(byte 2 of tData) & "," & byteToNum(byte 3 of tData) & "," & byteToNum(byte 4 of tData)
end repeat
repeat for each item p in "currentFrame,frameCount"
  try
    do "set the" && p && "of image" && quote & "Car" & quote && "to" && quote & "abc" & quote
  catch e
    put e
  end try
end repeat`);
  assert.deepEqual(ui.out, [
    "0 1 0",
    "1",
    "3 1 -1 false",
    "2 0,255,0",
    "3 0,0,255",
    "3 0,0,255",
    "1 255,0,0",
    "1 255,0,0",
    "3 0,0,255",
    'The currentFrame is a whole number, not "abc"',
    "The frameCount can't be set: it is how many frames the picture has",
  ]);
});

test("one frame of a GIF is read and changed by itself", async () => {
  // IMG-20 (maintainer, 2026-12-19). Red, green, and blue frames.
  const { h, ui } = await host({});
  await h.run(`function rgb tData
  return byteToNum(byte 2 of tData) & "," & byteToNum(byte 3 of tData) & "," & byteToNum(byte 4 of tData)
end rgb
create image "Car"
set the rect of image "Car" to 0,0,2,2
set the text of image "Car" to base64Decode("${MOVING_GIF}")
put 2 into n
put rgb(the imageData of frame n of image "Car") && rgb(the imageData of frame -1 of image "Car") && the length of the alphaData of frame 1 of image "Car"
create image "One"
set the rect of image "One" to 0,0,2,2
set the text of image "One" to the text of frame n + 1 of image "Car"
put the paintCompression of image "One" && the frameCount of image "One" && rgb(the imageData of image "One")
put (the text of frame 1 of image "One" is the text of image "One") && the length of the text of frame 9 of image "Car"
set the text of frame 1 of image "Car" to the text of frame 3 of image "Car"
set the imageData of frame 2 of image "Car" to the imageData of frame 1 of image "Car"
put the frameCount of image "Car" && rgb(the imageData of frame 1 of image "Car") && rgb(the imageData of frame 2 of image "Car") && rgb(the imageData of frame 3 of image "Car")
put the frameDurations of image "Car" is (200 & return & 200 & return & 200)
create button "B"
set the width of button "B" to 70
put "button 1" into frame
put the width of frame
repeat with i = 1 to 4
  try
    if i is 1 then set the text of frame 4 of image "Car" to the text of image "One"
    if i is 2 then set the text of frame 1 of image "Car" to "no picture"
    if i is 3 then get the text of frame 1 of button "B"
    if i is 4 then do "get the loc of frame 1 of image 1"
  catch e
    put e
  end try
end repeat`);
  assert.deepEqual(ui.out.slice(0, 9), [
    "0,255,0 0,0,255 4",
    "gif 0 0,0,255",
    "true 0",
    "3 0,0,255 0,0,255 0,0,255",
    "true",
    "70",
    "There is no frame 4: this image's picture has 3",
    "The text of a frame is a picture file. This isn't a picture libreXTalk knows",
    "Only an image has frames",
  ]);
  assert.match(ui.out[9], /A frame of an image has no property 'loc'/);
});

test("a GIF's frames keep the times a script gives them, at its playRate", async () => {
  // IMG-21, as OXT-Beyond's Dictionary (9.7.1) describes them.
  const { h, ui } = await host({});
  await h.run(`create image "Car"
put (the frameDurations of image "Car" is empty) && the playRate of image "Car"
set the rect of image "Car" to 0,0,2,2
set the text of image "Car" to base64Decode("${MOVING_GIF}")
set the frameDurations of image "Car" to 50 & return & return & 120.4 & return & 7
put the frameDurations of image "Car" is (50 & return & 200 & return & 120)
set the playRate of image "Car" to 0.5
put the playRate of image "Car" && line 1 of the frameDurations of image "Car"
clone image "Car"
put the playRate of it && line 1 of the frameDurations of it`);
  // What the page plays: 5, 20, and 12 hundredths, at half speed.
  const view = h.view();
  const src = JSON.stringify(view).match(/data:image\/gif;base64,([A-Za-z0-9+/=]+)/)[1];
  const file = Buffer.from(src, "base64");
  const delays = [];
  for (let i = file.indexOf("21f904", 0, "hex"); i >= 0; i = file.indexOf("21f904", i + 4, "hex")) delays.push(file.readUInt16LE(i + 4));
  assert.deepEqual(delays, [10, 40, 24]);
  await h.run(`set the frameDurations of image "Car" to empty
put the frameDurations of image "Car" is (200 & return & 200 & return & 200)
repeat for each item p in "playRate 0,playRate fast,frameDurations -1"
  try
    do "set the" && word 1 of p && "of image 1 to" && quote & word 2 of p & quote
  catch e
    put e
  end try
end repeat`);
  assert.deepEqual(ui.out, [
    "true 1",
    "true",
    "0.5 50",
    "0.5 50",
    "true",
    'The playRate of an image is a number above 0, not "0". Set its repeatCount to 0 to stop it',
    'The playRate of an image is a number above 0, not "fast". Set its repeatCount to 0 to stop it',
    'The frameDurations are milliseconds, 0 or more, one a line, not "-1"',
  ]);
});

test("an image's resizeQuality, its format, and the frame that is exported", async () => {
  // IMG-16, IMG-17, IMG-15: black and white, shown twice as wide.
  const { h, ui } = await host({});
  await h.run(`create image "Pic"
put the resizeQuality of image "Pic" && the paintCompression of image "Pic" && the dontDither of image "Pic"
set the rect of image "Pic" to 0,0,2,1
set the imageData of image "Pic" to numToByte(0) & numToByte(0) & numToByte(0) & numToByte(0) & numToByte(0) & numToByte(255) & numToByte(255) & numToByte(255)
set the rect of image "Pic" to 0,0,4,1
repeat for each item q in "normal,good,none"
  set the resizeQuality of image "Pic" to q
  put the imageData of image "Pic" into tData
  put the resizeQuality of image "Pic" && byteToNum(byte 2 of tData) && byteToNum(byte 6 of tData) && byteToNum(byte 10 of tData)
end repeat
export image "Pic" to tFile as BMP
create image "Copy"
set the rect of image "Copy" to 0,0,4,1
set the text of image "Copy" to tFile
put byteToNum(byte 6 of the imageData of image "Copy")
put the paintCompression of image "Pic"
try
  set the paintCompression of image "Pic" to "gif"
catch e
  put char 1 to 46 of e
end try
set the rect of image "Copy" to 0,0,2,2
set the text of image "Copy" to base64Decode("${MOVING_GIF}")
put the paintCompression of image "Copy"
set the repeatCount of image "Copy" to 0
set the currentFrame of image "Copy" to 2
export image "Copy" to tFrame as PNG
export image "Copy" to tWhole as GIF
set the text of image "Pic" to tFrame
put byteToNum(byte 2 of the imageData of image "Pic") && byteToNum(byte 3 of the imageData of image "Pic")
set the text of image "Pic" to tWhole
put the frameCount of image "Pic"`);
  assert.deepEqual(ui.out, [
    "normal rle false",
    "normal 0 0 255",
    "good 0 64 191",
    "good 0 64 191",
    "64",
    "png",
    "The paintCompression of an image can't be set:",
    "gif",
    "0 255",
    "3",
  ]);
});

test("the colors of an image are its picture's table, and can be changed", async () => {
  // IMG-14: each line takes the place of the color with that number; a
  // photo has no table.
  const { h, ui } = await host({});
  await h.run(`create image "Pic"
set the rect of image "Pic" to 0,0,4,1
put numToByte(0) & numToByte(255) & numToByte(0) & numToByte(0) into tRed
put numToByte(0) & numToByte(0) & numToByte(0) & numToByte(255) into tBlue
set the imageData of image "Pic" to tRed & tBlue & tRed & tBlue
put the colors of image "Pic" into tShow
replace return with "/" in tShow
put tShow
export image "Pic" to tGif as GIF
repeat for each item tKind in "png,gif"
  if tKind is "gif" then set the text of image "Pic" to tGif
  set the colors of image "Pic" to return & "yellow" & return & "green"
  put the colors of image "Pic" into tShow
  replace return with "/" in tShow
  put tShow
  put byteToNum(byte 6 of the imageData of image "Pic") && byteToNum(byte 8 of the imageData of image "Pic") && byteToNum(byte 2 of the imageData of image "Pic")
end repeat
try
  set the colors of image "Pic" to "red" & return & "no color"
catch tError
  put the colors of image "Pic" begins with "255,0,0"
end try
export image "Pic" to tPhoto as JPEG
set the text of image "Pic" to tPhoto
put "[" & the colors of image "Pic" & "]"
try
  set the colors of image "Pic" to "red"
catch tError
  put char 1 to 31 of tError
end try`);
  assert.deepEqual(ui.out, [
    "255,0,0/0,0,255",
    "255,0,0/255,255,0",
    "255 0 255",
    "255,0,0/255,255,0",
    "255 0 255",
    "true",
    "[]",
    "This image's picture has no tab",
  ]);
});

test("the IDE's menus write a plain & as && (a lone & marks the next letter as the mnemonic)", () => {
  // MNU-36: "Align & Distribute" would reach menuPick as "Align  Distribute".
  const html = readFileSync(new URL("./menubar.xtstack.html", import.meta.url), "utf8");
  for (const [, text] of html.matchAll(/xt-style="menu" text="([^"]*)"/g)) {
    const plain = text.replace(/&#10;/g, "\n").replace(/&amp;/g, "&");
    for (const item of plain.split("\n")) {
      assert.doesNotMatch(item.replace(/&&/g, ""), /&[^A-Za-z0-9]|&$/, `menu item "${item}"`);
    }
  }
});

test("an old Mac rate or 8-bit WAV plays as 16-bit at 44,100, the same length (SND-8)", () => {
  // A WAV file's bytes: rate, bits, and samples.
  const wav = (rate, bits, samples) => {
    const b = new Uint8Array(44 + samples.length);
    const v = new DataView(b.buffer);
    const put = (at, s) => [...s].forEach((c, i) => (b[at + i] = c.charCodeAt(0)));
    put(0, "RIFF");
    v.setUint32(4, 36 + samples.length, true);
    put(8, "WAVEfmt ");
    v.setUint32(16, 16, true);
    v.setUint16(20, 1, true);
    v.setUint16(22, 1, true);
    v.setUint32(24, rate, true);
    v.setUint32(28, (rate * bits) / 8, true);
    v.setUint16(32, bits / 8, true);
    v.setUint16(34, bits, true);
    put(36, "data");
    v.setUint32(40, samples.length, true);
    b.set(samples, 44);
    return b;
  };
  // 22,255 samples a second, 8-bit, as HyperCard stacks' sounds come in.
  const old = wav(22255, 8, new Uint8Array(22255).fill(255));
  const out = playableWav(old);
  const v = new DataView(out.buffer);
  assert.equal(v.getUint32(24, true), 44100);
  assert.equal(v.getUint16(34, true), 16);
  assert.equal(v.getUint32(40, true) / 2, 44100, "one second still");
  assert.equal(v.getInt16(44, true), 127 * 256, "the loudest 8-bit sample, as 16-bit");
  // Already 16-bit at a common rate, or not a WAV: kept as it is.
  const fine = wav(22050, 16, new Uint8Array(8));
  assert.equal(playableWav(fine), fine);
  const mp3 = new Uint8Array([0x49, 0x44, 0x33, 3, 0, 0, 0, 0, 0, 0, 0, 0]);
  assert.equal(playableWav(mp3), mp3);
});


test("larger pictures are Blob URLs, kept while shown and never saved (IMG-23)", async () => {
  const { h, ui, library } = await host({});
  // The page shows what these elements say.
  const page = { images: [] };
  h.pictureUrls = new PictureUrls(h.engine, () => [page]);
  const revoked = [];
  const revoke = URL.revokeObjectURL;
  URL.revokeObjectURL = (url) => {
    revoked.push(url);
    revoke.call(URL, url);
  };
  try {
    // Only a PNG's first bytes are looked at here: the rest is filling.
    const picture = (n) => {
      const bytes = Buffer.alloc(APART_FROM, n);
      Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]).copy(bytes);
      return `base64Decode("${bytes.toString("base64")}")`;
    };
    const src = (name) => Object.values(h.view().parts).find((p) => p.props.name === name)?.src;
    await h.run(`create image "A"\nset the text of image "A" to ${picture(1)}\ncreate image "B"\nset the text of image "B" to ${picture(1)}\ncreate button "Icon"\nset the icon of button "Icon" to the id of image "A"`);
    const first = src("A");
    assert.match(first, /^blob:/);
    const blob = await (await fetch(first)).blob();
    assert.deepEqual([blob.type, blob.size], ["image/png", APART_FROM]);
    // Equal data, an icon, and the view's list of windows: one URL.
    assert.equal(src("B"), first);
    const view = h.view();
    assert.equal(view.pictures, undefined);
    assert.equal(JSON.stringify(view).match(/blob:[^"]+/g).every((url) => url === first), true);
    assert.equal(Object.values(view.parts).find((p) => p.kind === "button").icons.icon, first);
    // A redraw keeps it.
    await h.run('set the left of image "A" to 50');
    assert.equal(src("A"), first);

    // Changed: a new URL. The old one stays while the view or page has it.
    await h.run(`set the text of image "A" to ${picture(2)}`);
    const second = src("A");
    assert.notEqual(second, first);
    h.pictureUrls.revokeUnused();
    assert.deepEqual(revoked, [], "image B has the first");
    await h.run('delete image "B"');
    page.images = [{ src: first }];
    h.view();
    h.pictureUrls.revokeUnused();
    assert.deepEqual(revoked, [], "the page still shows the first");
    page.images = [{ src: second }];
    h.pictureUrls.revokeUnused();
    assert.deepEqual(revoked, [first]);

    // What scripts read and what is saved have the picture itself.
    await h.run('put the number of bytes in the text of image "A"\nput the properties of image "A" into tAll\ncombine tAll using return and tab\nput "blob:" is in tAll\nsave this stack as "pic.xtstack.html"\nput the result');
    assert.deepEqual(ui.out, [String(APART_FROM), "false", ""]);
    const saved = library.open("pic.xtstack.html");
    assert.doesNotMatch(saved, /blob:|picture:\d/);
    assert.ok(saved.length > APART_FROM * 1.3, "the picture is in the file");

    // A smaller picture stays a data: URL.
    await h.run('create image "Small"\nset the text of image "Small" to base64Decode("iVBORw0KGgo=")');
    assert.match(src("Small"), /^data:image\/png/);

    // The engine replaced (its stacks closed): all go once out of the page.
    h.pictureUrls.close();
    page.images = [];
    h.pictureUrls.revokeUnused();
    assert.deepEqual(revoked, [first, second]);
    assert.equal(h.pictureUrls.kept.size, 0);
  } finally {
    URL.revokeObjectURL = revoke;
    clearTimeout(h.pictureUrls.timer);
  }
});

test("a 16-bit WAV's samples are read for Web Audio, each channel apart (SND-12)", () => {
  const wav = new Uint8Array(44 + 8);
  const v = new DataView(wav.buffer);
  const put = (at, text) => [...text].forEach((c, i) => (wav[at + i] = c.charCodeAt(0)));
  put(0, "RIFF");
  put(8, "WAVEfmt ");
  v.setUint32(16, 16, true);
  v.setUint16(20, 1, true);
  v.setUint16(22, 2, true);
  v.setUint32(24, 44100, true);
  v.setUint16(34, 16, true);
  put(36, "data");
  v.setUint32(40, 8, true);
  [16384, -32768, 0, 8192].forEach((n, i) => v.setInt16(44 + 2 * i, n, true));
  const { rate, channels } = wavSamples(wav);
  assert.equal(rate, 44100);
  assert.deepEqual(channels.map((c) => [...c]), [[0.5, 0], [-1, 0.25]]);
  assert.equal(wavSamples(new TextEncoder().encode("ID3 an MP3 is not a WAV")), null);
});

// SQLite for the page is built apart (tools/database.mjs); CI must have it.
const sqlite = await databaseText();
if (!sqlite && process.env.REQUIRE_DATABASE) throw new Error("xt-database-web isn't built");
const noSqlite = sqlite ? false : "xt-database-web isn't built (tools/database.mjs)";

async function databaseHost(storage = new FakeStorage()) {
  const library = new StackLibrary(storage);
  const { h, ui } = await host({}, library);
  h.databaseText = async () => sqlite;
  return { h, ui, library };
}

test("a page without SQLite says so, and loads it only for openDatabase (DB-6)", async () => {
  const { h, ui } = await host();
  let asked = 0;
  h.databaseText = async () => {
    asked++;
    throw new Error("not here");
  };
  await h.run('put "[" & openDatabases() & "]"\ntry\nexecuteSQL 1, "select 1"\ncatch e\nput e\nend try');
  assert.equal(asked, 0);
  await h.run('put openDatabase("sqlite", "a.db")');
  assert.equal(asked, 1);
  assert.equal(ui.out[0], "[]");
  assert.match(ui.out[1], /revdberr,invalid connection id/);
  assert.equal(ui.out[2], "revdberr,not here");
});

test("a page's databases work as xt's do, and stay in its files (DB-6)", { skip: noSqlite }, async () => {
  const storage = new FakeStorage();
  const { h, ui, library } = await databaseHost(storage);
  await h.run(`put openDatabase("sqlite", "/support/my.db") into d
executeSQL d, "create table t (id integer primary key, name text, data)"
put "Zoë" into n
put numToByte(0) & numToByte(255) into b
executeSQL d, "insert into t (name, data) values (:1, :2)", "n", "*bb"
put the result
put textDecode(dataFromQuery(,, d, "select id, name, hex(data) from t"), "UTF-8")
put dataFromQuery(,, d, "select date('now') > '2026', length(randomblob(8)), abs(strftime('%s', datetime('now','localtime')) - strftime('%s','now')) < 90000")
put openDatabase("sqlite", "/no/such/folder/x.db")
closeDatabase d
put there is a file "/support/my.db"`);
  assert.deepEqual(ui.out, ["1", "1\tZoë\t00FF", "1\t8\t1", "revdberr,unable to open database file", "true"]);
  assert.equal(new TextDecoder().decode(library.readFile("/support/my.db").slice(0, 15)), "SQLite format 3");
  // The next visit, a new page with the browser's storage.
  const next = await databaseHost(storage);
  await next.h.run(`put openDatabase("sqlite", "/support/my.db") into d
put textDecode(dataFromQuery(,, d, "select name from t"), "UTF-8")
closeDatabase d`);
  assert.deepEqual(next.ui.out, ["Zoë"]);
});

test("a database is written back after changes, but not half way through a transaction (DB-6)", { skip: noSqlite }, async () => {
  const { h, ui, library } = await databaseHost();
  const size = () => library.readFile("a.db").length;
  await h.run('global d\nput openDatabase("sqlite", "a.db") into d\nput there is a file "a.db"');
  assert.equal(size(), 0);
  await h.run('global d\nexecuteSQL d, "begin"\nexecuteSQL d, "create table t (x)"');
  await new Promise((r) => setTimeout(r, 400));
  assert.equal(size(), 0, "not while the transaction is open");
  await h.run("global d\ncommitDatabase d");
  const committed = size();
  assert.ok(committed > 0, "at once with commitDatabase");
  await h.run('global d\nrepeat 500 times\nexecuteSQL d, "insert into t values (hex(randomblob(50)))"\nend repeat');
  await new Promise((r) => setTimeout(r, 400));
  assert.ok(size() > committed, "soon after a change");
  // Reading the file from a script gives it as it is now.
  await h.run('global d\nexecuteSQL d, "delete from t"\nexecuteSQL d, "vacuum"\nput the number of bytes of url "binfile:a.db"');
  assert.deepEqual(ui.out, ["true", String(committed)]);
  // `/a.db` is the same file, so the two see each other's changes.
  await h.run('global d\nput openDatabase("sqlite", "/a.db") into e\nexecuteSQL e, "insert into t values (1)"\nput dataFromQuery(,, d, "select count(*) from t")');
  assert.equal(ui.out[2], "1");
});

test("attaching a database never replaces one the page has (DB-6)", { skip: noSqlite }, async () => {
  const { h, ui, library } = await databaseHost();
  await h.run(`put openDatabase("sqlite", "other.db") into o
executeSQL o, "create table precious (x)"
executeSQL o, "insert into precious values (42)"
closeDatabase o
put openDatabase("sqlite", "main.db") into d
executeSQL d, "attach database 'other.db' as o"
put the result
put dataFromQuery(,, d, "select x from o.precious")
executeSQL d, "insert into o.precious values (43)"
closeDatabase d
put openDatabase("sqlite", "main.db") into d
executeSQL d, "attach 'oth' || 'er.db' as o"
put the result
closeDatabase d
put openDatabase("sqlite", "other.db") into o
put dataFromQuery(",", ",", o, "select x from precious")
closeDatabase o`);
  assert.equal(ui.out[1], "42");
  assert.match(ui.out[2], /not authorized/);
  assert.equal(ui.out[3], "42,43");
  assert.ok(library.readFile("other.db").length > 0);
});

test("a write-ahead logging database opens in a page, and a file that isn't one says so (DB-6)", { skip: noSqlite }, async () => {
  const { h, ui, library } = await databaseHost();
  await h.run('put openDatabase("sqlite", "w.db") into d\nexecuteSQL d, "create table t (x)"\nexecuteSQL d, "insert into t values (7)"\ncloseDatabase d');
  const bytes = library.readFile("w.db").slice();
  bytes.fill(2, 18, 20);
  library.writeFile("w.db", bytes, false);
  library.writeFile("text.db", new TextEncoder().encode("Just a note, not a database.".repeat(40)), false);
  await h.run(`put openDatabase("sqlite", "w.db") into d
put dataFromQuery(,, d, "select x from t")
closeDatabase d
put openDatabase("sqlite", "text.db") into d
put dataFromQuery(,, d, "select x from t")
closeDatabase d`);
  assert.equal(ui.out[0], "7");
  assert.match(ui.out[1], /file is not a database/);
  assert.match(new TextDecoder().decode(library.readFile("text.db")), /^Just a note/);
});

/** A page whose microphone gives these blocks of samples, 44100 a second. */
function microphone(blocks, refuse) {
  const seen = { stopped: 0 };
  class AudioContext {
    sampleRate = 44100;
    resume = async () => {};
    close = async () => {};
    createMediaStreamSource = () => ({ connect: () => blocks.forEach((b) => seen.tap.onaudioprocess({ inputBuffer: { numberOfChannels: 1, getChannelData: () => Float32Array.from(b) } })) });
    createScriptProcessor = () => (seen.tap = { connect() {} });
  }
  const getUserMedia = async (asked) => {
    seen.asked = asked;
    if (refuse) throw Object.assign(new Error("no"), { name: refuse });
    return { getTracks: () => [{ stop: () => seen.stopped++ }] };
  };
  return { seen, page: { navigator: { mediaDevices: { getUserMedia } }, AudioContext } };
}

test("REC-1, REC-3 to REC-5: recording in the page", async () => {
  const { h, ui } = await host({});
  const { seen, page } = microphone([[0, 0.5], [-1, 1]]);
  h.recorder = new PageRecorder(page);
  await h.run('set the recordRate to 44.1\nrecord sound "Me"\nput the result & the recording && the recordLoudness\nstop recording\nput the recording && the length of audioClip "Me"\nput byteToNum(byte 45 of the text of audioClip "Me") && byteToNum(byte 46 of the text of audioClip "Me") && byteToNum(byte 47 of the text of audioClip "Me")'.replace("the length of audioClip \"Me\"", "length(the text of audioClip \"Me\")"));
  assert.deepEqual(ui.out, ["true 100", "false 48", "128 192 0"]);
  assert.equal(seen.stopped, 1);
  assert.equal(seen.asked.audio.noiseSuppression, false);
});

test("REC-4: a microphone that isn't allowed is in the result", async () => {
  for (const [refuse, want] of [["NotAllowedError", /isn't allowed/], ["NotFoundError", /no microphone/]]) {
    const { h, ui } = await host({});
    h.recorder = new PageRecorder(microphone([], refuse).page);
    await h.run('record sound "Me"\nput the result\nput the recording');
    assert.match(ui.out[0], want);
    assert.equal(ui.out[1], "false");
  }
});

test("REC-6: a WAV file of two channels", () => {
  const file = wavFile([Float32Array.of(0, 1), Float32Array.of(-1, 0)], 8000, 16);
  const view = new DataView(file.buffer);
  assert.equal(file.length, 52);
  assert.deepEqual([44, 46, 48, 50].map((at) => view.getInt16(at, true)), [0, -32768, 32767, 0]);
});

/** A page with one MIDI port each way, joined: what goes out comes in. */
function midiPage({ refuse = false } = {}) {
  const seen = { asked: 0, closed: 0, sent: [] };
  const input = Object.assign(new EventTarget(), { type: "input", name: "Keys", open: async () => {}, close: () => seen.closed++ });
  const arrive = (data, timeStamp = 0) => input.dispatchEvent(Object.defineProperties(new Event("midimessage"), { data: { value: Uint8Array.from(data) }, timeStamp: { value: timeStamp } }));
  const output = { type: "output", name: "Synth", open: async () => {}, close: () => seen.closed++, send: (data) => (seen.sent.push([...data]), arrive(data)) };
  const requestMIDIAccess = async () => {
    seen.asked++;
    if (refuse) throw new Error("no");
    return { inputs: new Map([["a", input]]), outputs: new Map([["b", output]]) };
  };
  return { seen, arrive, page: { navigator: { requestMIDIAccess } } };
}

test("MID-2 to MID-5, MID-7: MIDI in the page", async () => {
  const { h, ui } = await host({});
  const { seen, page } = midiPage();
  h.midi = new PageMidi({ page });
  await h.run(`put midiInputPorts() into tIns
put tIns[1] && the number of elements of tIns
put midiOpenInput(0) && midiOpenOutput("synth") && midiOpenOutput(5) && midiLastError()
midiNoteOn 2, 1, 60, 64
midiSend 2, numToByte(248)
put midiPoll(1) into tEvents
put the number of elements of tEvents && tEvents[1]["kind"] && tEvents[1]["data1"]
put midiOpenVirtualInput("Me") && midiLastError()
midiIgnoreTypes 1, true, false, true
midiSend 2, numToByte(248)
put midiPoll(1) into tEvents
put tEvents[1]["kind"]
midiClose 1
midiClose 2
get midiPoll(1)
put midiLastError()`);
  assert.deepEqual(ui.out, [
    "Keys 1",
    "1 2 0 There is no MIDI port 5",
    "1 noteOn 60",
    "0 A web page can't make virtual MIDI ports",
    "system",
    "There is no open MIDI port 1",
  ]);
  assert.deepEqual(seen.sent, [[144, 60, 64], [248], [248]]);
  assert.equal(seen.asked, 1);
  assert.equal(seen.closed, 2);
});

test("SCK-8: the app's sockets answer the engine, and a page has none", async () => {
  const { h, ui } = await host({});
  await h.run(`put "[" & the openSockets & "]"
try
open socket to "a.org:80"
catch e
put e
end try`);
  assert.deepEqual(ui.out, ["[]", "A web page has no sockets; the libreXTalk app and xt do"]);
  const calls = [];
  const words = (wire) => wire.split(",").map((w) => atob(w.slice(1)));
  const text = (s) => new TextEncoder().encode(s);
  h.native = {
    socket: async (call) => {
      const [name, , callback, about] = words(call);
      calls.push([name, callback, about]);
      return text(name === "read" ? "hello" : name === "accept" ? "8080" : "");
    },
    closeSockets: () => calls.push("closed"),
  };
  await h.run(`accept connections on port 0 with message "newClient"
put it
open socket to "a.org:80" with message "opened"
read from socket "a.org:80"
put it
create button "Net"
set the script of button "Net" to "on opened pSocket; put pSocket && the short name of me; end opened"`);
  assert.deepEqual(ui.out.slice(2), ["8080", "hello"]);
  assert.deepEqual(calls, [["accept", "newClient", "0"], ["open", "opened", "a.org:80"], ["read", "", "a.org:80"]]);
  h.native.onSocket({ target: 'button "Net"', message: "opened", args: `t${btoa("a.org:80")}` });
  await h.tick();
  assert.equal(ui.out.at(-1), "a.org:80 Net");
  h.stopLoads();
  assert.equal(calls.at(-1), "closed");
});

test("MID-6: a message that comes to the page is sent to the callback", async () => {
  const { h, ui } = await host({});
  const { arrive, page } = midiPage();
  const midi = new PageMidi({ page, arrived: (event) => h.engine.hostEvent(event) });
  h.midi = midi;
  await h.run(`create button "Player"
set the script of button "Player" to "on mouseUp; get midiOpenInput(0, " & quote & "gotMIDI" & quote & "); end mouseUp; on gotMIDI pPort, pEvent; put the short name of me && pPort && pEvent[" & quote & "data1" & quote & "]; end gotMIDI"
send "mouseUp" to button "Player"`);
  arrive([0x90, 60, 64]);
  arrive([0x90, 62, 64]);
  await h.tick();
  assert.deepEqual(ui.out, ["Player 1 60", "Player 1 62"]);
  midi.stop();
  arrive([0x90, 64, 64]);
  await h.tick();
  assert.equal(ui.out.length, 2);
});

test("MID-11: a take in the page counts from its start, and the callback hears too", async () => {
  const { h, ui } = await host({});
  const { arrive, page } = midiPage();
  page.performance = { now: () => 5000 };
  h.midi = new PageMidi({ page, arrived: (event) => h.engine.hostEvent(event) });
  await h.run(`create button "Player"
set the script of button "Player" to "on mouseUp; get midiOpenInput(0, " & quote & "gotMIDI" & quote & "); end mouseUp; on gotMIDI pPort, pEvent; put pEvent[" & quote & "data1" & quote & "]; end gotMIDI"
send "mouseUp" to button "Player"
midiStartRecording 1`);
  arrive([0x90, 60, 64], 5250);
  arrive([0x80, 60, 64], 5750.5);
  await h.tick();
  await h.run(`put midiStopRecording(1) into t
put t[1]["time"] && t[2]["time"] && t[2]["text"]
put (midiStopRecording(1) is empty) && midiLastError()`);
  assert.deepEqual(ui.out.slice(0, 3), ["60", "60", "250 750.5 noteOff C4 velocity 64 channel 1"]);
  assert.match(ui.out[3], /Nothing is being recorded/);
});

/** A take of a script's own: `kind number value time` for each message. */
const takeOf = (...events) =>
  events.map((e, i) => e.split(" ").map((v, n) => `put "${v}" into tTake[${i + 1}]["${["kind", "data1", "data2", "time"][n]}"]`).join("\n")).join("\n");

test("MID-14: a take played in the page, each message at its moment", async () => {
  const { h, ui } = await host({});
  const { page } = midiPage();
  page.performance = performance;
  const sent = [];
  h.midi = new PageMidi({ page, arrived: (event) => h.engine.hostEvent(event) });
  const access = await page.navigator.requestMIDIAccess();
  [...access.outputs.values()][0].send = (data, at) => sent.push([[...data], at]);
  await h.run(`create button "Player"
set the script of button "Player" to "on mouseUp; get midiOpenOutput(0); ${takeOf("noteOn 60 90 0", "noteOff 60 64 300").replaceAll("\n", "; ").replaceAll('"', '" & quote & "')}; midiPlayTake 1, tTake, " & quote & "over" & quote & "; end mouseUp; on over pPort; put " & quote & "over" & quote & " && pPort && midiTakeIsPlaying(pPort); end over"
send "mouseUp" to button "Player"
put midiTakeIsPlaying(1)`);
  for (let i = 0; i < 100 && ui.out.length < 2; i++) {
    await new Promise((r) => setTimeout(r, 20));
    await h.tick();
  }
  assert.deepEqual(ui.out, ["true", "over 1 false"]);
  assert.deepEqual(sent.map((s) => s[0]), [[0x90, 60, 90], [0x80, 60, 64]]);
  assert.ok(Math.abs(sent[1][1] - sent[0][1] - 300) < 0.01);
});

test("MID-14: stopping a take in the page ends its notes", async () => {
  const { h, ui } = await host({});
  const { page } = midiPage();
  page.performance = performance;
  const sent = [];
  h.midi = new PageMidi({ page });
  const access = await page.navigator.requestMIDIAccess();
  [...access.outputs.values()][0].send = (data) => sent.push([...data]);
  await h.run(`get midiOpenOutput(0)
${takeOf("noteOn 60 90 0", "noteOn 64 90 0", "controlChange 64 127 0", "noteOff 60 64 1", "noteOff 64 64 60000")}
midiPlayTake 1, tTake
midiStopTake 1
put midiTakeIsPlaying(1)`);
  assert.deepEqual(ui.out, ["false"]);
  assert.deepEqual(sent.slice(4), [[0x80, 64, 64], [0xb0, 64, 0]]);
});

test("MID-3: MIDI that isn't allowed, or isn't there, says so", async () => {
  for (const [page, want] of [[midiPage({ refuse: true }).page, /isn't allowed/], [{ navigator: {} }, /has no MIDI/]]) {
    const { h, ui } = await host({});
    h.midi = new PageMidi({ page });
    await h.run("put midiOpenOutput(0)\nput midiLastError()");
    assert.equal(ui.out[0], "0");
    assert.match(ui.out[1], want);
  }
});

test("the system's dates are described for the engine, in the person's own form (DAT-9)", async () => {
  const { systemDateForms } = await import("./dates.mjs");
  const us = systemDateForms("en-US");
  assert.equal(us["date.short"], "%#m/%#d/%y");
  assert.equal(us["date.abbr"], "%a, %b %#d, %Y");
  assert.equal(us["date.long"], "%A, %B %#d, %Y");
  assert.equal(us["time.long"], "%#I:%M:%S %p");
  assert.equal(us["time.halves"], "AM\nPM");
  assert.equal(us["date.days.abbr"].split("\n")[0], "Sun");
  const german = systemDateForms("de-DE");
  assert.equal(german["date.short"], "%d.%m.%y");
  assert.equal(german["date.long"], "%A, %#d. %B %Y");
  assert.equal(german["time.short"], "%H:%M");
  assert.equal(german["date.months.long"].split("\n")[2], "März");
  // Western digits and a month by number, whatever the language's own.
  const japanese = systemDateForms("ja-JP");
  assert.match(japanese["date.long"], /^%Y年%#m月%#d日/);
  assert.match(systemDateForms("ar-EG")["date.short"], /%#?d/);
  // The engine writes them.
  const { h, ui } = await host({});
  h.engine.setHostInfo({ ...german, utcOffset: "0" });
  await h.run(`set the useSystemDate to true
put "3/2/2027 7:04 PM" into tWhen
convert tWhen to long system date
put tWhen
put the date is the system date`);
  assert.deepEqual(ui.out, ["Dienstag, 2. März 2027", "true"]);
});
