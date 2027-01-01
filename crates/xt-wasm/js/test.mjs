// Tests of the WebAssembly engine, run in Node.js with its built-in test
// runner. Build the module first:
//
//   cargo build -p xt-wasm --profile wasm-release --target wasm32-unknown-unknown
//   node --test crates/xt-wasm/js/test.mjs
//
// XT_WASM can point at another build of xt_wasm.wasm.

import { test } from "node:test";
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { XtEngine } from "./xt.mjs";

const wasmPath =
  process.env.XT_WASM ??
  fileURLToPath(
    new URL("../../../target/wasm32-unknown-unknown/wasm-release/xt_wasm.wasm", import.meta.url),
  );
const wasmBytes = await readFile(wasmPath);

/** A fresh engine and a list collecting what `put` shows. */
async function engine() {
  const e = await XtEngine.instantiate(wasmBytes);
  const out = [];
  return { e, out, message: (t) => out.push(t) };
}

test("a script runs and its output comes back", async () => {
  const { e, out, message } = await engine();
  await e.runScript('put "hello"\nput 6 * 7\nput word 2 of "a b c"', { message });
  assert.deepEqual(out, ["hello", "42", "b"]);
});

test("the page can ask whether a message is heard (EVT-12)", async () => {
  const { e, out, message } = await engine();
  await e.runScript(
    'create button "A"\nset the script of button "A" to "on mouseUp" & return & "end mouseUp"\nput the long id of button "A"',
    { message },
  );
  assert.equal(e.heard(out[0], "mouseUp"), true);
  assert.equal(e.heard(out[0], "mouseStillDown"), false);
});

test("quit stops the scripts and tells the page its exit code (QIT-1)", async () => {
  const { e, out, message } = await engine();
  const quits = [];
  await e.runScript("put 1\nquit 4\nput 2", { message, quit: (code) => quits.push(code) });
  assert.deepEqual(out, ["1"]);
  assert.deepEqual(quits, [4]);
  await e.runScript("put 3", { message, quit: (code) => quits.push(code) });
  assert.deepEqual(out, ["1", "3"]);
  assert.deepEqual(quits, [4]);
});

test("startUp: the next stack opened hears startup, once (STU-1)", async () => {
  const { e, out, message } = await engine();
  const handler = 'set the script of stack "S" to "on startup" & return & "put" && quote & "started" & quote & return & "end startup"';
  await e.runScript(`create stack "S"\n${handler}\nclose stack "S"`, { message });
  e.startUp();
  await e.runScript('open stack "S"\nclose stack "S"\nopen stack "S"', { message });
  assert.deepEqual(out, ["started"]);
});

test("the clipboard goes to the page, and comes from it (CPY-4, CPY-5)", async () => {
  const { e, out, message } = await engine();
  const copied = [];
  await e.runScript('put "hi" into the clipboard\nput " there" after the clipboard\nput the clipboard', {
    message,
    writeClipboard: (kinds) => copied.push(kinds),
  });
  assert.deepEqual(copied.at(-1), [["text", btoa("hi there")]]);
  // Another program's text; and when it can't be read, the engine's own.
  await e.runScript('put the clipboardData["text"]', { message, clipboard: async () => `text/plain\t${btoa("theirs")}` });
  await e.runScript('put the clipboardData["text"]', { message });
  assert.deepEqual(out, ["text", "theirs", "theirs"]);
});

test("objects copied in OpenXTalk are pasted (CPY-9)", async () => {
  const { e, out, message } = await engine();
  const warnings = [];
  const copied = async (name) => {
    const data = await readFile(new URL(`../../xt-stackfile/tests/clipboard/${name}.bin`, import.meta.url));
    const clipboard = async () => `marks\t\ncom.runrev.livecode.objects-1\t${data.toString("base64")}`;
    return { message, clipboard, warn: (w) => warnings.push(w.message) };
  };
  await e.runScript(
    'put the clipboard\npaste\nput the number of controls && word 1 of line 2 of field "ClipTwo" && the number of controls of group "ClipThree"\nput the uNote of field "ClipTwo" && line 2 of the script of button "ClipOne"',
    await copied("controls"),
  );
  assert.deepEqual(out, ["objects", "6 two 2", "kept beep"]);
  await e.runScript('paste\nput the number of cards && the number of this card && the number of controls', await copied("card"));
  assert.equal(out.at(-1), "2 2 6");
  assert.deepEqual(warnings, []);
});

test("reading a chunk that doesn't exist is empty, with a warning (CHK-15, WRN-1)", async () => {
  const { e, out, message } = await engine();
  const warnings = [];
  await e.runScript('on f\n  put "[" & word 9 of "a b" & "]"\nend f\nf', {
    message,
    warn: (w) => warnings.push(w),
  });
  assert.deepEqual(out, ["[]"]);
  assert.equal(warnings.length, 1);
  assert.equal(warnings[0].handler, "f");
  assert.equal(warnings[0].line, 2);
  assert.match(warnings[0].message, /out of range: word 9/);
});

test("handlers and functions work", async () => {
  const { e, out, message } = await engine();
  await e.runScript(
    "function twice n\n  return n * 2\nend twice\nrepeat with i = 1 to 3\n  put twice(i)\nend repeat",
    { message },
  );
  assert.deepEqual(out, ["2", "4", "6"]);
});

test("a wait becomes a sleep the page controls", async () => {
  const { e, out, message } = await engine();
  const sleeps = [];
  await e.runScript('put 1\nwait 2 seconds\nput 2', {
    message,
    sleep: async (ms) => sleeps.push(ms),
  });
  assert.deepEqual(out, ["1", "2"]);
  assert.ok(sleeps.length >= 1);
});

test("dialogs are answered by async handlers", async () => {
  const { e, out, message } = await engine();
  const seen = [];
  await e.runScript(
    [
      'answer "Sure?" with "Yes" or "No"',
      "put it",
      'ask "Name?" with "Anon"',
      "put it",
      'answer file "Open:" of type "txt"',
      'put it & "/" & the result',
    ].join("\n"),
    {
      message,
      answer: async (req) => {
        seen.push(req);
        return 1;
      },
      ask: async (req) => `${req.default}ymous`,
      dialog: async () => null,
    },
  );
  assert.deepEqual(out, ["No", "Anonymous", "/Cancel"]);
  assert.deepEqual(seen[0], { kind: "answer", prompt: "Sure?", buttons: ["Yes", "No"] });
});

test("pick is answered with a button and line numbers (PCK-1)", async () => {
  const { e, out, message } = await engine();
  const seen = [];
  await e.runScript(
    [
      'pick multiple "Which?" from "Ace" & return & "King" & return & "Queen" at 10,20',
      "put it",
      'pick "One?" from "a" with "Quit" or "Skip" or "Go"',
      "put it",
    ].join("\n"),
    {
      message,
      pick: async (req) => {
        seen.push(req);
        return seen.length === 1 ? { button: 1, lines: [3, 1] } : { button: 0, lines: [] };
      },
    },
  );
  assert.deepEqual(out, ["1,3", "-1"]);
  assert.deepEqual(seen[0], {
    kind: "pick",
    prompt: "Which?",
    items: ["Ace", "King", "Queen"],
    buttons: ["Cancel", "OK"],
    multiple: true,
    at: "10,20",
  });
  // With no handler: the last button, nothing chosen.
  out.length = 0;
  await e.runScript('pick "Any?" from "a"\nput "[" & it & "]"', { message });
  assert.deepEqual(out, ["[]"]);
});

test("a stack saved by the page opens again", async () => {
  const disk = new Map();
  const files = {
    save: async (req) => disk.set(req.path, req.text),
    open: async (req) => {
      if (!disk.has(req.path)) throw new Error(`No such file: ${req.path}`);
      return disk.get(req.path);
    },
  };
  {
    const { e, message } = await engine();
    await e.runScript(
      'create stack "Web"\ncreate button "Go"\nsave this stack as "web.xtstack.html"',
      { message, ...files },
    );
  }
  assert.match(disk.get("web.xtstack.html"), /<xt-button id="3" name="Go"><\/xt-button>/);

  // A new engine, as if the page had been loaded again.
  const { e, out, message } = await engine();
  await e.runScript(
    [
      'open stack "web.xtstack.html"',
      "put the short name of this stack",
      "put the name of button 1",
      "try",
      '  open stack "missing.xtstack.html"',
      "catch err",
      '  put "caught: " & err',
      "end try",
    ].join("\n"),
    { message, ...files },
  );
  assert.deepEqual(out, [
    "Web",
    'button "Go"',
    "caught: No such file: missing.xtstack.html",
  ]);
});

test("errors reject with the message and line", async () => {
  const { e } = await engine();
  await assert.rejects(e.runScript('put 1\nput 1 + "x"'), (err) => {
    assert.equal(err.line, 2);
    return true;
  });
  // The engine is ready for the next script.
  const out = [];
  await e.runScript("put 5", { message: (t) => out.push(t) });
  assert.deepEqual(out, ["5"]);
});

test("the time is the page's time", async () => {
  const { e, out, message } = await engine();
  const before = Math.floor(Date.now() / 1000);
  await e.runScript("put the seconds\nput random(6) <= 6", { message });
  const seconds = Number(out[0]);
  assert.ok(seconds >= before && seconds <= before + 5, `seconds: ${out[0]}`);
  assert.equal(out[1], "true");
});

test("the platform, processor, and environment of the WebAssembly build", async () => {
  const { e, out, message } = await engine();
  await e.runScript("put the platform\nput the processor\nput the environment", { message });
  assert.deepEqual(out, ["HTML5", "JS", "browser"]);
});

test("shell access is never available", async () => {
  const { e } = await engine();
  // Everything is allowed by level (ULV-2), but a browser has no shells.
  await assert.rejects(e.runScript('do "ls" as sh'), /does not allow shell/);
});

test("setHostInfo answers the standard library's hostInfo", async () => {
  const e = await XtEngine.instantiate(wasmBytes);
  e.setHostInfo({ appearance: "dark", systemVersion: "web" });
  const out = [];
  await e.runScript("put the sysAppearance && the systemVersion", { message: (t) => out.push(t) });
  assert.deepEqual(out, ["dark web"]);
});

test("an engine that traps stops, says why, and is never called again", async () => {
  // WEB-1: a trap leaves the engine half changed. Here one is made by hand:
  // a Rust panic ends in the same WebAssembly.RuntimeError.
  const { e, message } = await engine();
  const why = [];
  e.onStop = (reason) => why.push(reason);
  const real = e.x;
  let calls = 0;
  e.x = {
    ...real,
    xt_run() {
      calls++;
      throw new WebAssembly.RuntimeError("unreachable");
    },
  };
  e.load('put "hi"');
  assert.throws(() => e.run(), (err) => err.name === "EngineStopped" && err.reason === "unreachable");
  assert.equal(e.stopped, "unreachable");
  assert.deepEqual(why, ["unreachable"]);
  // Not called again: not even the load, which would still work.
  assert.throws(() => e.load('put "again"'), /The engine has stopped: unreachable/);
  assert.throws(() => e.run(), /stopped/);
  assert.equal(calls, 1);
  assert.equal(why.length, 1);
  void message;
});

test("an error in a script doesn't stop the engine", async () => {
  // WEB-1: only a trap does.
  const { e } = await engine();
  e.load("put 1 +");
  assert.equal(e.stopped, "");
  assert.equal(e.load('put "ok"').status !== undefined, true);
});

test("a running script is stopped from outside, unless it may not be", async () => {
  // INT-1 to INT-3
  const { e } = await engine();
  const out = [];
  const handlers = { message: (t) => out.push(t) };
  let turns = 0;
  const count = setInterval(() => turns++, 0);
  setTimeout(() => out.push(e.interrupt()), 150);
  await e.runScript('repeat forever\nend repeat\nput "after"', handlers);
  clearInterval(count);
  assert.deepEqual(out.splice(0), [true]);
  // The loop let other things run.
  assert.ok(turns > 0);
  // The clock moves in a loop that never waits.
  await e.runScript("put the milliseconds into t\nrepeat until the milliseconds > t + 20\nend repeat\nput 1", handlers);
  assert.deepEqual(out.splice(0), ["1"]);
  // A wait ends at once.
  const from = performance.now();
  setTimeout(() => e.interrupt(), 20);
  await e.runScript('wait 5 seconds\nput "after"', handlers);
  assert.ok(performance.now() - from < 3000);
  // One that may not be stopped is told, if it asks.
  setTimeout(() => out.push(e.interrupt()), 150);
  await e.runScript('set the allowInterrupts to false\nrepeat until the interrupt\nend repeat\nput "told"', handlers);
  assert.deepEqual(out.splice(0), [false, "told"]);
});

test("the front card's parts are sent once, and are in the view and its window (BKD-5)", async () => {
  const { e, message } = await engine();
  await e.runScript('create button "A"\ncreate field "B"', { message });
  const view = e.view();
  const names = (parts) => Object.values(parts).map((p) => p.props.name);
  assert.deepEqual(names(view.parts), ["A", "B"]);
  const front = Object.values(view.windows).find((w) => w.top === true || w.top === "true");
  assert.equal(front.parts, view.parts);
  assert.equal(view.partsOf, undefined);
  // A window draws a menubar group apart, so the two differ.
  await e.runScript('create group "Bar"\nset the menubar of this stack to "Bar"', { message });
  const barred = e.view();
  assert.deepEqual(names(barred.parts), ["A", "B", "Bar"]);
  assert.deepEqual(names(Object.values(barred.windows).find((w) => w.ref === front.ref).parts), ["A", "B"]);
});

test("only the controls that changed are sent, and the view is whole (BKD-7)", async () => {
  const { e, message } = await engine();
  const handlers = { message };
  const names = (view) => Object.values(view.parts).map((p) => p.props.name);
  await e.runScript('create button "A"\ncreate button "B"\ncreate group "G"\ncreate button "C" in group "G"', handlers);
  const first = e.view();
  await e.runScript('set the label of button "C" to "new"\nset the same of button "A" to "card id 1002"', handlers);
  const second = e.view();
  const [a1, b1, g1] = Object.values(first.parts);
  const [a2, b2, g2] = Object.values(second.parts);
  assert.notEqual(a1, a2);
  assert.equal(b1, b2);
  assert.equal(Object.values(g1.parts)[0].props.label, "");
  assert.equal(Object.values(g2.parts)[0].props.label, "new");
  // Nothing changed: every control is the same object again.
  assert.deepEqual(Object.values(e.view().parts).slice(0, 2), [a2, b2]);
  // As an engine gives it that has sent nothing yet.
  const kept = JSON.stringify(e.view());
  e.shown = null;
  assert.equal(JSON.stringify(e.view()), kept);
  await e.runScript('delete button "A"', handlers);
  assert.deepEqual(names(e.view()), ["B", "G"]);
  // Shown again after a view without it.
  await e.runScript('create card', handlers);
  assert.deepEqual(names(e.view()), []);
  await e.runScript("go first card", handlers);
  assert.deepEqual(names(e.view()), ["B", "G"]);
});
