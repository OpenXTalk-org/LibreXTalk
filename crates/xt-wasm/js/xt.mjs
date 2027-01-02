// xt.mjs: the JavaScript side of libreXTalk's WebAssembly engine.
//
// It works the same in a browser and in Node.js:
//
//   import { XtEngine } from "./xt.mjs";
//   const engine = await XtEngine.instantiate(wasmBytes);
//   await engine.runScript('answer "Sure?" with "Yes" or "No"\nput it', {
//     message: (text) => console.log(text),
//     answer: async (req) => 0,              // index of the chosen button
//   });
//
// The engine never blocks. When a script needs something from the page (a
// dialog, a file to save or open), `run` comes back "waiting" with a
// request; `runScript` passes the request to the matching handler, gives
// the handler's answer back to the engine, and carries on. A `wait` in the
// script becomes a timer, so the page stays responsive.

const encoder = new TextEncoder();
const decoder = new TextDecoder();

/** How long a script runs before the browser gets a turn (INT-1). */
const TURN_MS = 50;

/** After whatever the browser has waiting. A message, as a timer waits
 *  several milliseconds once a few have followed each other. */
function nextTurn() {
  return new Promise((done) => {
    const { port1, port2 } = new MessageChannel();
    port1.onmessage = () => {
      port1.close();
      done();
    };
    port2.postMessage(null);
  });
}

export class XtEngine {
  /** Load the engine from the bytes of `xt_wasm.wasm`. */
  static async instantiate(wasmBytes) {
    // The module imports nothing, so it needs no import object.
    const { instance } = await WebAssembly.instantiate(wasmBytes, {});
    return new XtEngine(instance.exports);
  }

  constructor(exports) {
    this.x = exports;
    /**
     * Why the engine stopped, once it has (WEB-1): a trap leaves its state
     * half changed, so it is never called again. Empty while it runs.
     */
    this.stopped = "";
    /** Called once, with the reason, when the engine stops. */
    this.onStop = null;
  }

  // ----- the raw calls: each returns the engine's JSON answer -------------

  /** Load a script: its handlers are kept, its statements run on `run`. */
  load(source) {
    return this.#call("xt_load", source);
  }

  /** Run until the script finishes, sleeps, or waits for the page. The
   *  engine has no clock of its own here, so it gets the page's. */
  run() {
    return this.#call("xt_run", undefined, Date.now());
  }

  /** `pick` (PCK-1): the button pressed (from 0) and the chosen line
   *  numbers (from 1). */
  replyPicked(button, lines) {
    return this.#call("xt_reply_picked", `${button}\n${(lines ?? []).join(",")}`);
  }

  /** `answer`: the chosen button, counting from 0. */
  replyButton(index) {
    return this.#call("xt_reply_button", undefined, index);
  }

  /** `ask` or a dialog form: the reply, or null if the person cancelled. */
  replyText(text) {
    return text === null || text === undefined
      ? this.#call("xt_reply_cancel")
      : this.#call("xt_reply_text", String(text));
  }

  /** `save stack`: the text was saved. */
  replySaved() {
    return this.#call("xt_reply_saved");
  }

  /** The value of JavaScript the page ran (JS-1), as text. */
  replyScript(value) {
    return this.#call("xt_reply_script", String(value));
  }

  /** What a url held (URL-1): bytes (a Uint8Array) or text. */
  replyData(content) {
    const bytes = typeof content === "string" ? encoder.encode(content) : content;
    return this.#call("xt_reply_data", toBase64(bytes));
  }

  /**
   * `open stack`: the file's bytes (a Uint8Array, for binary stacks such
   * as `.oxtstack`) or text.
   */
  replyOpened(file) {
    if (typeof file === "string") return this.#call("xt_reply_opened", file);
    return this.#call("xt_reply_opened_data", toBase64(file));
  }

  /** `save stack` or `open stack` failed; the script sees an error. */
  replyFailed(message) {
    return this.#call("xt_reply_failed", String(message));
  }

  /** The cursors of `view()` alone (CUR-6). */
  cursors() {
    return this.#call("xt_view", "cursors").view;
  }

  /** What the page should show now: the stack, the card, and its parts. */
  view() {
    // BKD-7: a control that is as it was comes as `{ same: ref }`, and is
    // the very object it was in the last view.
    const before = this.shown;
    const shown = new Map();
    const whole = (value) => {
      if (value === null || typeof value !== "object") return value;
      if (value.same !== undefined) {
        const was = shown.get(value.same) ?? before?.get(value.same);
        if (!was) throw new Error(`The view has no "${value.same}" to keep`);
        shown.set(value.same, was);
        return was;
      }
      if (value.ref !== undefined && value.props !== undefined) {
        shown.set(value.ref, value);
        if (value.parts === undefined) return value;
      }
      for (const key in value) {
        const inner = value[key];
        // Properties hold whatever a script put there.
        if (key !== "props" && inner !== null && typeof inner === "object") value[key] = whole(inner);
      }
      return value;
    };
    // If this one can't be read whole, the next starts afresh.
    this.shown = null;
    const view = whole(this.#call("xt_view", before ? "changes" : "first").view);
    this.shown = shown;
    // BKD-5: said once, in their window.
    if (view?.partsOf) {
      view.parts = Object.values(view.windows).find((w) => w.ref === view.partsOf).parts;
      delete view.partsOf;
    }
    return view;
  }

  /**
   * Have `view()` give pictures of at least `from` bytes apart (IMG-23), as
   * `picture:7`; its `pictures` lists each of these with the picture's type.
   * For a page that keeps pictures itself: otherwise each is in the view as
   * a `data:` address, made again every time.
   */
  picturesApart(from) {
    this.x.xt_pictures_apart(from);
  }

  /**
   * A copy of the bytes of a picture in the last view (IMG-23), read
   * straight from the module's memory. Ask before the next call.
   */
  pictureApart(address) {
    const number = Number(address.slice("picture:".length));
    return new Uint8Array(this.x.memory.buffer, this.x.xt_picture_ptr(number), this.x.xt_picture_len(number)).slice();
  }

  /**
   * Tell the engine about the system, for the standard library's
   * `hostInfo`: for example `{ appearance: "dark" }`, which `the
   * systemAppearance` then reports.
   */
  setHostInfo(info) {
    return this.#call("xt_host_info", JSON.stringify(info));
  }

  /**
   * Like setHostInfo, then run what it set off: a new `appearance` sends
   * `systemAppearanceChanged` to the current card (THM-6).
   */
  async updateHostInfo(info, handlers = {}) {
    this.#check(this.setHostInfo(info), handlers);
    return this.#runLoaded(handlers);
  }

  /** Tell the engine the screen's size, for `the screenRect`. */
  setScreen(width, height) {
    return this.#call("xt_screen", undefined, Math.max(0, Math.round(width)), Math.max(0, Math.round(height)));
  }

  /** Add a pack of icons, patterns, and cursors (PIC-1), given as its text. */
  addPictures(pack) {
    this.#check(this.#call("xt_pictures", pack), {});
  }

  /**
   * A window action from the window manager, then run the messages it
   * sends: `{action: "focus"}`, `{action: "close"}`, or `{action: "move",
   * rect: "l,t,r,b"}`, each with the stack's `ref`.
   */
  async windowAction(request, handlers = {}) {
    this.#check(this.#call("xt_window", JSON.stringify(request)), handlers);
    await this.#runLoaded(handlers);
  }

  /** Choose a menu item (a line number, `parent|child` path, or label) and
   *  run the `menuPick` it sends. */
  async chooseMenuItem(ref, item, handlers = {}) {
    // `{ line }` is the item's line, as a system's own menu says it: its
    // name could be a number too (MNU-51).
    const choice = typeof item === "object" ? { line: String(item.line) } : { item: String(item) };
    this.#check(this.#call("xt_menu", JSON.stringify({ ref, ...choice })), handlers);
    await this.#runLoaded(handlers);
  }

  /** Set a property from the page, as a field does when someone types. */
  setProperty(ref, name, value) {
    return this.#check(this.#call("xt_set_property", JSON.stringify({ ref, name, value })), {});
  }

  // ----- the convenient loop ------------------------------------------

  /**
   * Load and run a script to the end. `handlers` may have:
   *   message(text)                     text from `put`
   *   answer(req)  -> button index      req: { prompt, buttons }
   *   ask(req)     -> text or null      req: { prompt, default }
   *   dialog(req)  -> text or null      req: { form, prompt, default, types }
   *   save(req)    -> (nothing)         req: { path, text }; throw to fail
   *   open(req)    -> file text         req: { path }; throw to fail
   *   sleep(ms)    -> a promise          defaults to a timer
   * Handlers may be async. Rejects with an Error if the script fails.
   * Resolves with "finished", or with "modal" when the script waits for a
   * modal stack to close: events (clicks, window actions) carry it on.
   */
  async runScript(source, handlers = {}) {
    this.#check(this.load(source), handlers);
    return this.#runLoaded(handlers);
  }

  /**
   * Send an event from the page, such as `mouseUp` when a button is
   * clicked, and run its handler to the end with the same `handlers` as
   * `runScript`. A message nobody handles does nothing.
   */
  async sendEvent(ref, message, handlers = {}, args = []) {
    this.#check(this.#call("xt_send", JSON.stringify({ ref, message, args })), handlers);
    return this.#runLoaded(handlers);
  }

  /** The program is starting: the next stack opened gets `startup` (STU-1). */
  startUp() {
    this.#call("xt_start_up");
  }

  /**
   * A press on line `line` of a field (0 below its lines): if it is a list
   * field, its lines are chosen and selectionChanged runs (LFD-4). Answers
   * whether it was a list field's, so the release sends mouseUp, or
   * mouseRelease below the lines.
   */
  async listClick(ref, line, extend, toggle, handlers = {}) {
    const answer = this.#call("xt_list_click", JSON.stringify({ ref, line, extend, toggle }));
    this.#check(answer, handlers);
    if (answer.taken !== true) return false;
    await this.#runLoaded(handlers);
    return true;
  }

  /**
   * A cell of an unlocked table entered (`text` null: openCell) or left
   * with `text` (it goes in the cell; closeCell if it changed) (TBL-9,
   * TBL-10). Answers whether a message ran.
   */
  async cellEvent(ref, row, column, text, handlers = {}) {
    const request = { ref, row, column };
    if (text !== null && text !== undefined) request.text = String(text);
    const answer = this.#call("xt_cell_event", JSON.stringify(request));
    this.#check(answer, handlers);
    if (answer.sent !== true) return false;
    await this.#runLoaded(handlers);
    return true;
  }

  /**
   * After an event has run: was it left to the page (EVT-1)? True when no
   * handler took it or it was passed on, so the page does the default
   * (types the key, starts a new line).
   */

  eventPassed() {
    return this.#call("xt_event_passed").passed === true;
  }

  /**
   * The short names of the mainstacks with changes not saved (IDE-4): at
   * once, without running a script, as a page about to close must decide.
   */
  changedStacks() {
    return this.#call("xt_changed_stacks").stacks ?? [];
  }

  /** The person's selection in a field, in characters from 0 (SEL-2). */
  setFieldScroll(ref, x, y) {
    return this.#call("xt_scrolled", JSON.stringify({ ref, x, y }));
  }

  /** `seq`: the view's selectionSeq the page had shown (SEL-11). */
  setSelection(ref, start, end, seq) {
    return this.#call("xt_selection", JSON.stringify({ ref, start, end, seq }));
  }

  /**
   * Drag and drop (DRG-2): op "begin" (with ref and text, files, html),
   * "state", or "end". Answers { accept, action }.
   */
  drag(op, ref = "", data = {}) {
    const answer = this.#call("xt_drag", JSON.stringify({ op, ref, ...data }));
    return answer?.drag ?? { accept: false, action: "copy" };
  }

  /** Where the pointer is, card-relative, and whether it's down (EVT-2). */
  setPointer(x, y, down, click = false, extra = {}) {
    return this.#call("xt_pointer", JSON.stringify({ x, y, down, click, ...extra }));
  }

  /**
   * The person edits a card with the mouse (EDM-4): op "press" with x and y,
   * or "box" with left, top, right, and bottom, and `extend` for Shift. Says
   * whether something was there, after running any handler it set off.
   */
  async edit(op, ref, data, handlers = {}) {
    const { hit } = this.#check(this.#call("xt_edit", JSON.stringify({ op, ref, ...data })), handlers);
    await this.#runLoaded(handlers);
    return hit === true;
  }

  /**
   * Where a drag would put things now (EDM-5, EDM-6): op "move" with dx and
   * dy, or "resize" with those, control, and handle. Changes nothing. Answers
   * [reference, rect before, rect after] for each control.
   */
  editPreview(op, ref, data) {
    const answer = this.#call("xt_edit", JSON.stringify({ op, ref, ...data, preview: true }));
    return Object.values(answer.places ?? {}).map((p) => Object.values(p));
  }

  /**
   * What dragging a path's handle would make (GRC-6): data has control,
   * index (from 1), x, and y on the card. Changes nothing. Answers
   * { svgpath, rect, pathBox, pathHandles }, or {} if it isn't one.
   */
  pathPreview(ref, data) {
    const answer = this.#call("xt_edit", JSON.stringify({ op: "point", ref, ...data, preview: true }));
    return answer.path ?? {};
  }

  /**
   * The control an object tool would make (TL-8), as in the view, from a
   * press at x1, y1 to x2, y2; null where it would make none.
   */
  createPreview(ref, data) {
    return this.#call("xt_edit", JSON.stringify({ op: "create", ref, ...data, preview: true })).part ?? null;
  }

  /**
   * Would anything hear `message` sent to `ref` (EVT-12): a handler on its
   * message path, or edit mode taking it. Runs nothing.
   */
  heard(ref, message) {
    return this.#call("xt_heard", JSON.stringify({ ref, message })).heard === true;
  }

  /**
   * What can complete the word before `at` in a field's script (IDE-9):
   * { from, choices: [{ label, kind, note, insert, stops }] }, each stop
   * { number, start, length } in `insert`. With `snippet`, a snippet's
   * name, only that one. Runs nothing.
   */
  complete(ref, text, at, snippet = "") {
    const { offer } = this.#call("xt_complete", JSON.stringify({ ref, text, at: String(at), snippet }));
    for (const choice of offer.choices) {
      const stops = choice.stops ? choice.stops.split(",") : [];
      choice.stops = stops.map((s) => {
        const [number, start, length] = s.split(" ").map(Number);
        return { number, start, length };
      });
    }
    return offer;
  }

  /**
   * What each piece of a script is (IDE-8): [{ start, length, kind }], in
   * order, counted as JavaScript counts. Runs nothing.
   */
  scriptWords(script) {
    const { words } = this.#call("xt_script_words", script);
    if (!words) return [];
    return words.split(",").map((w) => {
      const [start, length, kind] = w.split(" ");
      return { start: Number(start), length: Number(length), kind };
    });
  }

  /**
   * What a paint stroke so far paints (PNT-15), while the mouse is down:
   * `points` is "x,y x,y ..." on the card. Changes nothing. Answers null
   * when nothing would be painted, else { image (its reference, or "" for
   * the new image the stroke makes), rect [left, top, width, height] on
   * the card, width, height (its pixels), changed [x, y, width, height],
   * rgba } with the changed box's pixels, read straight from the module's
   * memory.
   */
  paintPreview(ref, points) {
    const answer = this.#call("xt_paint_preview", JSON.stringify({ ref, points }));
    const frame = answer.frame;
    if (!frame) return null;
    const len = this.x.xt_bytes_len();
    // A copy: the memory may move on the next call.
    frame.rgba = new Uint8ClampedArray(this.x.memory.buffer, this.x.xt_bytes_ptr(), len).slice();
    return frame;
  }

  /** The fonts of the font files in use (FNT-8), by address, as the view's
   *  `fonts` has them. */
  fonts() {
    return this.#call("xt_font", "").fonts;
  }

  /** The file of one of them, as bytes; null when it is gone. */
  fontBytes(address) {
    this.#call("xt_font", address);
    const len = this.x.xt_bytes_len();
    return len ? new Uint8Array(this.x.memory.buffer, this.x.xt_bytes_ptr(), len).slice() : null;
  }

  /**
   * A picture file no browser draws, such as a QuickDraw picture (IMG-22),
   * as PNG bytes, or null when it can't be read.
   */
  picturePng(bytes) {
    const { png } = this.#call("xt_picture_png", JSON.stringify({ picture: toBase64(bytes) }));
    return png ? Uint8Array.from(atob(png), (c) => c.charCodeAt(0)) : null;
  }

  /** An image's SVG drawn as a PNG (DRW-4): { src, width, height, png }. */
  setPixels(ref, data) {
    return this.#call("xt_pixels", JSON.stringify({ ref, ...data }));
  }

  /** A click landed in a field's text, before character `index` (EVT-5). */
  /** The keyboard focus moved to a control, or away for "" (EVT-20). */
  setFocus(ref) {
    return this.#call("xt_focus", JSON.stringify({ ref }));
  }

  setClickChar(ref, index) {
    return this.#call("xt_click_char", JSON.stringify({ ref, char: index }));
  }

  /**
   * A sound the page played has ended (SND-2), so `the sound` is `done`
   * again, unless another has started since.
   */
  soundDone(name) {
    return this.#call("xt_sound_done", String(name));
  }

  /**
   * Turn debugging on (DBG-2), for an IDE: `stacks` are the names of its own
   * stacks, which go on while a script is paused. None turns it off.
   */
  setDebugging(stacks) {
    return this.#check(this.#call("xt_debugging", JSON.stringify({ stacks })), {});
  }

  /**
   * What became of an address being loaded (URL-17): `{id, got, total}`, or
   * `{id, reply}` when it is done. Call `tick` then, for the messages.
   */
  webNews(news) {
    return this.#call("xt_web_news", JSON.stringify(news));
  }

  /**
   * A message from outside for an object, such as MIDI that came in
   * (MID-6): `{target, message, args}`, the values as FGN-4 writes them.
   * Call `tick` then, which sends it.
   */
  hostEvent(event) {
    return this.#call("xt_host_event", JSON.stringify(event));
  }

  /**
   * The keys held down (KEY-4): `{shift, option, command, control,
   * capsLock}` as booleans and `keys`, an array of key codes.
   */
  setKeys({ shift = false, option = false, command = false, control = false, capsLock = false, keys = [] } = {}) {
    return this.#call(
      "xt_keys",
      JSON.stringify({ shift, option, command, control, capsLock, keys: keys.join(",") }),
    );
  }

  /**
   * Milliseconds until a message sent `in` some time is due, or null when
   * none is waiting (TMR-2). Call `tick` then.
   */
  idleMs = null;

  /** Send the messages sent `in` some time that are due, and run them. */
  async tick(handlers = {}) {
    return this.#runLoaded(handlers);
  }

  /** Lets a sleeping script go on at once. */
  #wake = null;

  /**
   * Stop the script that is running (INT-2), as Command-period does.
   * Answers whether it stops; if its stack or the allowInterrupts says it
   * may not be, `the interrupt` is true for it instead.
   */
  interrupt() {
    const stopping = this.#call("xt_interrupt").status === "stopping";
    if (stopping) this.#wake?.();
    return stopping;
  }

  async #runLoaded(handlers) {
    let turn = performance.now();
    for (;;) {
      const answer = this.#check(this.run(), handlers);
      this.idleMs = answer.status === "idle" ? answer.ms : null;
      // Idle: the script is done; a timer is due later.
      if (answer.status === "idle") return "finished";
      // Paused for the debugger (DBG-3): its windows' events carry it on,
      // or a message due for one of them.
      if (answer.status === "debugging") {
        this.idleMs = answer.ms ?? null;
        return "debugging";
      }
      if (answer.status === "finished" || answer.status === "modal") return answer.status;
      if (answer.status === "sleeping") {
        const sleep = handlers.sleep ?? ((ms) => new Promise((r) => setTimeout(r, ms)));
        await Promise.race([sleep(answer.ms), new Promise((r) => (this.#wake = r))]);
        this.#wake = null;
        turn = performance.now();
      } else if (answer.status === "paused") {
        // INT-1: a long script lets the browser handle keys now and then,
        // but not one that no key can stop (INT-3).
        if (answer.keys && performance.now() - turn > TURN_MS) {
          // CUR-6: its cursor is shown then.
          handlers.pause?.();
          await nextTurn();
          turn = performance.now();
        }
      } else if (answer.status === "waiting") {
        this.#check(await this.#serve(answer.request, handlers), handlers);
      }
    }
  }

  async #serve(req, handlers) {
    const handler = handlers[req.kind];
    switch (req.kind) {
      case "answer":
        return this.replyButton(handler ? await handler(req) : 0);
      case "pick": {
        // `{ button, lines }`; with no handler, like a headless host: the
        // last button, nothing chosen.
        const picked = handler ? await handler(req) : null;
        return this.replyPicked(picked?.button ?? req.buttons.length - 1, picked?.lines ?? []);
      }
      case "ask":
      case "dialog":
        // Without a handler, behave like a headless host: accept the
        // suggestion, or cancel when there is none.
        if (!handler) return this.replyText(req.default === "" ? null : req.default);
        return this.replyText(await handler(req));
      case "measure":
        // The room a control's text needs (MSR-1), as "width,height". With
        // no handler, the engine estimates.
        return this.replyText(handler ? await handler(req) : null);
      case "snapshot":
        // An object as a PNG file (SNP-1): a Uint8Array.
        if (!handler) return this.replyFailed("This page can't take a snapshot");
        try {
          return this.replyData(await handler(req));
        } catch (e) {
          return this.replyFailed(`snapshot: ${e?.message ?? String(e)}`);
        }
      case "print":
        // Print pages of cards (PRN-4); the text it gives is the result.
        if (!handler) return this.replyFailed("This page can't print");
        try {
          // A PDF's bytes (PRN-6), or text.
          const done = (await handler(req)) ?? "";
          return this.replyData(typeof done === "string" ? new TextEncoder().encode(done) : done);
        } catch (e) {
          return this.replyFailed(`print: ${e?.message ?? String(e)}`);
        }
      case "javascript": {
        if (!handler) return this.replyFailed("JavaScript isn't available here");
        try {
          return this.replyScript(scriptText(await handler(req)));
        } catch (e) {
          return this.replyFailed(`JavaScript error: ${e?.message ?? String(e)}`);
        }
      }
      // FGN-1: a library outside the engine, such as a database's; both
      // ways the values are a line of text only the engine and it read.
      case "foreign": {
        if (!handler) return this.replyFailed(`${req.name}: this page has no ${req.library} library`);
        try {
          return this.replyScript(String(await handler(req)));
        } catch (e) {
          return this.replyFailed(e?.message ?? String(e));
        }
      }
      // SHL-1: the app ran the command: its status, a line break, and output.
      case "shell": {
        if (!handler) return this.replyFailed("Shell commands aren't available here");
        try {
          return this.replyScript(String(await handler(req)));
        } catch (e) {
          return this.replyFailed(e?.message ?? String(e));
        }
      }
      case "listFolder": {
        // The names in a folder, one a line (FLD-2): a handler gives an
        // array of names, or, for `the detailed files` (FLD-3), of
        // `{name, size, created, modified, accessed}` (seconds), which
        // become the engine's detailed lines.
        if (!handler) return this.replyFailed("This page can't list folders");
        try {
          const names = (await handler(req)).map((e) => (typeof e === "string" ? e : detailedLine(e)));
          return this.replyData(new TextEncoder().encode(names.join("\n")));
        } catch (e) {
          return this.replyFailed(e?.message ?? String(e));
        }
      }
      // CPY-5: lines of a kind's name, a tab, and its data in base64. If it
      // can't be read, the engine's own clipboard stands.
      case "clipboard": {
        if (!handler) return this.replyFailed("This page can't read the clipboard");
        try {
          return this.replyData(new TextEncoder().encode(await handler(req)));
        } catch (e) {
          return this.replyFailed(e?.message ?? String(e));
        }
      }
      case "readUrl":
      case "writeUrl": {
        if (!handler) return this.replyFailed(`This page can't ${req.kind === "readUrl" ? "read" : "write"} "${req.url}"`);
        try {
          if (req.kind === "readUrl") return this.replyData(await handler(req));
          await handler({ ...req, data: fromBase64(req.data ?? "") });
          return this.replySaved();
        } catch (e) {
          return this.replyFailed(e?.message ?? String(e));
        }
      }
      // VFS-1: the page's files and folders. `exists` gives true or false;
      // `createFolder`, `deletePath`, and `renamePath` (SYS-2) are done, or
      // throw why not.
      case "exists": {
        if (!handler) return this.replyScript("false");
        try {
          return this.replyScript((await handler(req)) ? "true" : "false");
        } catch {
          return this.replyScript("false");
        }
      }
      // SCK-8: a socket command, whose answer is bytes. A page has no
      // sockets, so the list of open ones is empty.
      case "socket": {
        try {
          if (handler) return this.replyData(await handler(req));
          if (req.list) return this.replyData(new Uint8Array());
          return this.replyFailed("A web page has no sockets; the libreXTalk app and xt do");
        } catch (e) {
          return this.replyFailed(e?.message ?? String(e));
        }
      }
      // SYS-3: a fact about the system; empty when the page doesn't know.
      case "systemFact": {
        try {
          return this.replyScript(String((await handler?.(req)) ?? ""));
        } catch {
          return this.replyScript("");
        }
      }
      case "createFolder":
      case "deletePath":
      case "renamePath": {
        const verb = { createFolder: "make folders", deletePath: "delete files", renamePath: "rename files" }[req.kind];
        if (!handler) return this.replyFailed(`This page can't ${verb}`);
        try {
          await handler(req);
          return this.replySaved();
        } catch (e) {
          return this.replyFailed(e?.message ?? String(e));
        }
      }
      case "save":
      case "open":
        if (!handler) return this.replyFailed(`This page can't ${req.kind} stack files`);
        try {
          const result = await handler(req);
          if (req.kind === "save") return this.replySaved();
          return this.replyOpened(result instanceof Uint8Array ? result : String(result));
        } catch (e) {
          return this.replyFailed(e?.message ?? String(e));
        }
      default:
        throw new Error(`Unknown request from the engine: ${req.kind}`);
    }
  }

  #check(answer, handlers) {
    for (const text of answer.messages ?? []) handlers.message?.(text);
    if (answer.beeps) handlers.beep?.(answer.beeps);
    // Events not to tell any more (EVT-24).
    for (const kind of answer.flushed ?? []) handlers.flushEvents?.(kind);
    // `popup button` (MNU-30): `{ref, menu, card, x, y}`, to open at that
    // point of the card, or at the mouse; chooseMenuItem tells the choice.
    if (answer.openMenu) handlers.openMenu?.(answer.openMenu);
    // `quit` (QIT-1): the scripts have stopped; the page says so.
    if (typeof answer.quit === "number") handlers.quit?.(answer.quit);
    // What a script put on the clipboard (CPY-5), for the system's: each
    // kind's name and data (base64).
    if (answer.clipboard) handlers.writeClipboard?.(answer.clipboard);
    // URL-17: addresses to load in the background, and ones to stop.
    for (const load of answer.loads ?? []) handlers.load?.(load);
    for (const id of answer.stopLoads ?? []) handlers.stopLoad?.(id);
    // Sounds (SND-2): stop the one playing, then play the new one. The
    // handler calls `done` when it ends, which `soundDone` reports.
    if (answer.stopSound) handlers.stopSound?.();
    for (const s of answer.sounds ?? []) {
      const sound = { ...s, data: fromBase64(s.data ?? "") };
      if (handlers.play) handlers.play(sound, () => this.soundDone(s.name));
      else this.soundDone(s.name);
    }
    // Warnings (WRN-1): something that is probably a mistake but not an
    // error, such as reading a chunk that doesn't exist. The browser's
    // console by default; a handler may show them elsewhere.
    for (const w of answer.warnings ?? []) {
      if (handlers.warn) handlers.warn(w);
      else {
        const where = [w.handler && `in ${w.handler}`, w.line && `line ${w.line}`]
          .filter(Boolean)
          .join(", ");
        console.warn(`libreXTalk warning${where ? ` (${where})` : ""}: ${w.message}`);
      }
    }
    if (answer.status === "error") {
      const where = answer.error.line ? ` (line ${answer.error.line})` : "";
      const err = new Error(answer.error.message + where);
      err.line = answer.error.line;
      throw err;
    }
    return answer;
  }

  // ----- moving text across the boundary --------------------------------

  #call(name, text, ...args) {
    if (this.stopped) throw new EngineStopped(this.stopped);
    try {
      return this.#callInside(name, text, ...args);
    } catch (e) {
      // Only a trap stops the engine: a WebAssembly.RuntimeError, from a
      // panic or running out of memory or stack. JSON or other errors of
      // the page's own leave it running.
      if (!(e instanceof WebAssembly.RuntimeError)) throw e;
      this.stopped = this.#whyStopped(e);
      this.onStop?.(this.stopped);
      throw new EngineStopped(this.stopped);
    }
  }

  /** The panic's message the module kept, or what the trap says. */
  #whyStopped(trap) {
    let panic = "";
    try {
      const len = this.x.xt_panic_len?.() ?? 0;
      if (len > 0) panic = decoder.decode(new Uint8Array(this.x.memory.buffer, this.x.xt_panic_ptr(), len));
    } catch {
      // The module can't say: the trap's own words will do.
    }
    return panic || trap.message || "the engine trapped";
  }

  #callInside(name, text, ...args) {
    if (text !== undefined) {
      const bytes = encoder.encode(text);
      const ptr = this.x.xt_input(bytes.length);
      // Ask for the memory after `xt_input`: making room may have grown it.
      new Uint8Array(this.x.memory.buffer, ptr, bytes.length).set(bytes);
    }
    this.x[name](...args);
    const out = new Uint8Array(
      this.x.memory.buffer,
      this.x.xt_output_ptr(),
      this.x.xt_output_len(),
    );
    return JSON.parse(decoder.decode(out));
  }
}

/** A call to an engine that has stopped (WEB-1); `reason` says why. */
export class EngineStopped extends Error {
  constructor(reason) {
    super(`The engine has stopped: ${reason}`);
    this.name = "EngineStopped";
    this.reason = reason;
  }
}

/** Bytes as base64, a piece at a time so large data doesn't overflow. */
function toBase64(bytes) {
  let text = "";
  for (let i = 0; i < bytes.length; i += 0x8000) {
    text += String.fromCharCode(...bytes.subarray(i, i + 0x8000));
  }
  return btoa(text);
}

/** base64 back to bytes. */
function fromBase64(text) {
  const raw = atob(text);
  const bytes = new Uint8Array(raw.length);
  for (let i = 0; i < raw.length; i++) bytes[i] = raw.charCodeAt(i);
  return bytes;
}

/**
 * A JavaScript value as xTalk text (JS-1): nothing is empty, text and
 * numbers as they are, anything else as JSON.
 */
export function scriptText(value) {
  if (value === undefined || value === null) return "";
  if (typeof value === "string") return value;
  if (typeof value === "number" || typeof value === "boolean" || typeof value === "bigint") return String(value);
  try {
    return JSON.stringify(value) ?? String(value);
  } catch {
    return String(value);
  }
}

/**
 * `urlEncode` as the engine does it (URL-6), on the name's UTF-8 bytes:
 * letters, digits, `-._*` stay, a space is `+`, the rest `%XX`.
 */
function urlEncode(text) {
  let out = "";
  for (const b of new TextEncoder().encode(text)) {
    const c = String.fromCharCode(b);
    if (/[A-Za-z0-9\-._*]/.test(c)) out += c;
    else if (c === " ") out += "+";
    else out += "%" + b.toString(16).toUpperCase().padStart(2, "0");
  }
  return out;
}

/**
 * One line of `the detailed files` (FLD-3), the same eleven items as
 * `FileInfo::line` in the engine; what the page doesn't know is empty.
 */
export function detailedLine({ name, size, created, modified, accessed }) {
  const n = (v) => (v === undefined || v === null ? "" : String(v));
  return [urlEncode(name), n(size), "", n(created), n(modified), n(accessed), "", "", "", "", ""].join(",");
}
