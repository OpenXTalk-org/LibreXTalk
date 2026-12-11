// screen.mjs: libreXTalk running in a web page, around one screen element.
//
// The engine, its host, and everything between them and the page: events
// from the card run one at a time, timers wake the engine up, the screen
// redraws when the view changes, keys outside fields and menu shortcuts go
// to the front window, and the browser's size, light or dark setting, and
// system colors are reported to the engine. The test page (index.html) and
// standalone players (player.html) both run this, so a standalone behaves
// exactly like the page it was tried in.

import { XtEngine } from "../crates/xt-wasm/js/xt.mjs";
import { BrowserHost } from "./host.mjs";
import { KEPT_FOLDERS } from "./library.mjs";
import { canListFonts, detectFonts, listFonts, mayListFonts } from "./fonts.mjs";
import { describeWindows, findShortcut, forgetScrolls, renderScreen, measurePart, runInBrowserPart, renderMenubar } from "./backend.mjs";
import { NativeApp } from "./native.mjs";
import { after } from "./timer.mjs";

/**
 * The CSS system colors that carry the person's real system choices: the
 * selection color and the accent color. The others (Canvas, ButtonFace,
 * ...) are only the browser's defaults for plain form controls, so the
 * engine's built-in theme draws surfaces, text, and borders (THM-3).
 */
const SYSTEM_COLORS = {
  selection: "Highlight",
  focusRing: "AccentColor",
};

/** How soon a second click makes a double-click (EVT-9), as most systems. */
const DOUBLE_CLICK_MS = 500;


/**
 * The mouse messages sent only when something on the message path handles
 * them (EVT-12): the frequent ones, whose sending does nothing else. Keys
 * (whose default needs to know if they were passed), drags, and a field's
 * messages are always sent.
 */
const QUIET_UNHEARD = new Set([
  "mouseDown",
  "mouseUp",
  "mouseStillDown",
  "mouseEnter",
  "mouseLeave",
  "mouseRelease",
  "mouseDoubleDown",
  "mouseDoubleUp",
  "mouseDownInBackdrop",
  "mouseUpInBackdrop",
]);
export class Screen {
  /**
   * @param {object} options
   * @param {HTMLElement} options.view the element stacks are drawn in
   * @param {object} options.ui the page's dialogs and messages (PageUi)
   * @param {object} options.library files and saved stacks (StackLibrary)
   * @param {(e: Error) => void} [options.onError] shows a script error
   * @param {(view: object) => void} [options.onDraw] after each redraw
   * @param {(why: string) => void} [options.onEngineStop] the engine has
   *   stopped, and why (WEB-1): a crash, never a script's error
   * @param {HTMLElement} [options.ignoreKeysFrom] an editor whose keys stay its own
   * @param {HTMLElement} [options.menubar] where the defaultMenubar is drawn
   *   (MNU-16), as a desktop's menu bar
   */
  constructor({ view, ui, library, onError, onDraw, onEngineStop, ignoreKeysFrom = null, menubar = null }) {
    this.view = view;
    this.menubar = menubar;
    // The hideBackdrop (BDR-2): the page is marked while another program is
    // in front, so a backdrop that hides then does.
    const win = view.ownerDocument?.defaultView;
    const root = view.ownerDocument?.documentElement;
    if (win && root) {
      win.addEventListener("blur", () => root.classList.add("xt-away"));
      win.addEventListener("focus", () => root.classList.remove("xt-away"));
    }
    this.ui = ui;
    this.library = library;
    this.onError = onError ?? ((e) => console.error(e));
    this.onDraw = onDraw ?? (() => {});
    this.onEngineStop = onEngineStop ?? (() => {});
    this.ignoreKeysFrom = ignoreKeysFrom;
    this.host = null;
    this.wasmBytes = null;
    // In a native app (STA-3), the stack whose window is the app's own
    // window: drawn with no frame, because the real window manager draws
    // one around it (STA-4).
    this.nativeStack = null;
    // The size that stack and the real window last agreed on, and a timer
    // that runs while the window is changing to a new one (STA-8).
    this.nativeSize = "";
    this.fitting = null;
    // The same for their place (STA-9): where the program says the window is,
    // the place last agreed on, and a timer that runs while it moves.
    this.place = null;
    this.nativePlace = "";
    this.placing = null;
    // Where the window's corner is on the screen: the stack's own place.
    this.corner = { left: 0, top: 0 };
    // The native app around the page (STA-5), or null.
    this.native = NativeApp.find();
    if (this.native) {
      this.native.onMenu = (ref, line) => this.events.pick(ref, line);
      this.native.onPlace = (place) => {
        this.place = place;
        this.reportScreen();
        this.#followNativePlace();
      };
    }
    this.queue = Promise.resolve();
    this.timer = null;
    // The view last drawn: when an event changes nothing visible, the
    // screen isn't rebuilt, so focus and a click in progress are kept.
    this.drawn = "";
    // An educator can set the highest user level in the page's address:
    // ?maxUserLevel=2 (ULV-2). Otherwise everything is allowed.
    this.maxUserLevel = new URLSearchParams(location.search).get("maxUserLevel");
    this.darkQuery = matchMedia("(prefers-color-scheme: dark)");
    this.events = this.#cardEvents();
    // The fonts for the fontNames (FNT-1): the common ones found here at
    // first, then every installed one where this page may know them: in a
    // native app the program lists them, and Chrome and Edge do once the
    // person has allowed it.
    this.fonts = detectFonts(document);
    if (globalThis.ipc?.postMessage) {
      globalThis.xtSetFonts = (names) => this.setFonts(names);
      globalThis.ipc.postMessage("fonts");
    } else {
      mayListFonts().then((yes) => yes && this.useInstalledFonts()).catch(() => {});
    }

    // The screen's size is the screenRect, now and whenever it changes.
    new ResizeObserver(() => {
      this.reportScreen();
      this.#followNativeWindow();
    }).observe(view);
    // A change of light or dark while the page is open: queued like a
    // click, so it never cuts into a running script (THM-6).
    this.darkQuery.addEventListener("change", () => {
      if (this.host) this.enqueue(() => this.host.updateHostInfo(this.systemInfo()));
    });
    // The keys held down, for the shiftKey, the keysDown, and the rest
    // (KEY-4): told to the engine as they change, before any handler runs.
    for (const name of ["keydown", "keyup", "pointerdown", "pointermove"]) {
      document.addEventListener(name, (e) => this.#trackKeys(e), true);
    }
    addEventListener("blur", () => this.#trackKeys(null));
    document.addEventListener("keydown", (e) => this.#keyOutsideFields(e));
    document.addEventListener("keydown", (e) => this.#menuShortcut(e));
  }

  /** Start with the engine's WebAssembly bytes. */
  async start(wasmBytes) {
    this.wasmBytes = wasmBytes;
    await this.newEngine();
    this.show();
  }

  /** A fresh engine: variables and stacks start over. */
  async newEngine() {
    const engine = await XtEngine.instantiate(this.wasmBytes);
    engine.onStop = (why) => this.onEngineStop(why);
    forgetScrolls();
    this.host = new BrowserHost(engine, this.ui, this.library);
    this.host.browserParts = runInBrowserPart;
    this.host.measure = (part) => measurePart(this.view, part);
    this.host.native = this.native;
    this.host.onSleep = () => this.show({ waiting: true });
    this.drawn = "";
    this.reportScreen();
    this.host.setHostInfo(this.systemInfo());
  }

  /**
   * Run a job after the ones before it (events, scripts, timers), then
   * redraw. Returns the queue, which never rejects: errors go to onError.
   */
  /**
   * A double-click (EVT-9): a press on the same part soon after its click
   * sends mouseDoubleDown, and its release mouseDoubleUp, in place of
   * mouseDown and mouseUp, as xTalk engines do. A third click starts over.
   */
  doubled(ref, message) {
    const now = performance.now();
    if (message === "mouseDown") {
      const last = this.lastClick;
      this.lastClick = null;
      this.doubleOn = last && last.ref === ref && now - last.at < DOUBLE_CLICK_MS ? ref : null;
      return this.doubleOn ? "mouseDoubleDown" : message;
    }
    if (message === "mouseUp") {
      if (this.doubleOn === ref) {
        this.doubleOn = null;
        return "mouseDoubleUp";
      }
      this.lastClick = { ref, at: now };
    }
    return message;
  }

  enqueue(job) {
    // A stopped engine (WEB-1) runs nothing more: its timers and events end
    // here, rather than each giving the same error.
    this.queue = this.queue
      .then(() => (this.host?.engine.stopped ? undefined : job()))
      .catch((e) => this.onError(e))
      .finally(() => this.#afterRun());
    return this.queue;
  }

  /** After every run: redraw, and wake up for the next timer (TMR-2). */
  #afterRun() {
    this.show();
    this.timer?.();
    this.timer = null;
    const ms = this.host?.idleMs;
    if (ms != null) this.timer = after(Math.max(0, ms), () => this.enqueue(() => this.host.tick()));
  }

  /**
   * Draw the screen if the view changed. `waiting`: a script is in the
   * middle of a wait, so a locked screen (SCR-1) stays as it is.
   */
  show({ waiting = false } = {}) {
    // A stopped engine (WEB-1) leaves its last drawing as it was.
    if (!this.host || this.host.engine.stopped) return;
    try {
      const full = this.host.view();
      if (waiting && (full.lockScreen === true || full.lockScreen === "true")) return;
      this.native?.showMenus(full, this.nativeStack);
      if (this.menubar) renderMenubar(this.menubar, full, this.events);
      const bare = withoutNativeFrame(full, this.nativeStack, !!this.native?.menus);
      this.corner = cornerOf(bare, this.nativeStack) ?? this.corner;
      // Before the test for changes below: a stack that only moved looks the
      // same in its window.
      this.#placeNativeWindow();
      const view = insideWindow(bare, this.nativeStack);
      const json = JSON.stringify(view);
      if (json === this.drawn && this.view.firstChild) return;
      this.drawn = json;
      this.host.setHostInfo(frameInfo(bare, this.nativeStack, this.place));
      renderScreen(this.view, view, this.events);
      this.onDraw(view);
      this.#fitNativeWindow(full);
    } catch (e) {
      this.onError(e);
    }
  }

  reportScreen() {
    this.host?.setScreen(this.view.clientWidth, this.view.clientHeight);
    // In a native app, the real screens (STA-9); in a browser, the one
    // screen is the page, at the browser's pixel scale (WIN-31).
    if (this.place) this.host?.setHostInfo(screenInfo(this.place.screens));
    else this.host?.setHostInfo({ screenPixelScales: String(globalThis.devicePixelRatio || 1) });
  }

  /**
   * The person resized the native app's real window (STA-7): its stack
   * becomes that size, which sends `resizeStack`, as a resize corner does.
   */
  #followNativeWindow() {
    // While the window changes to the stack's size, the stack leads.
    if (!this.nativeStack || this.fitting) return;
    this.enqueue(() => {
      const w = Object.values(this.host.view().windows ?? {}).find((w) => w.ref === this.nativeStack);
      const frame = this.view.querySelector(".xt-window.xt-top");
      // Behind another window it waits for the next change of size.
      if (!w || !frame || String(w.top) !== "true" || String(w.resizable) === "false") return;
      const rect = rectToFill(
        w.rect,
        [frame.offsetWidth, frame.offsetHeight],
        [this.view.clientWidth, this.view.clientHeight],
      );
      if (!rect) return;
      // Agreed before its handlers run: if they change the size again, the
      // window follows that.
      this.nativeSize = sizeOf(rect);
      return this.host.resizeWindow(w.ref, rect);
    });
  }

  /** Ask the program where its window is, before any stack opens (STA-9). */
  async findNativeWindow() {
    try {
      this.place = (await this.native?.window()) ?? null;
    } catch {
      // Some systems don't say. The window is then all the screen there is.
    }
    this.reportScreen();
  }

  /**
   * From now on this stack's window is the native app's real one. It goes
   * where the stack was saved or a script put it, as in LiveCode, if that is
   * on this screen; otherwise the stack goes where the window is.
   */
  useNativeWindow(ref) {
    this.nativeStack = ref;
    this.drawn = "";
    const bare = withoutNativeFrame(this.host.view(), ref, !!this.native?.menus);
    const box = describeWindows(bare).find((w) => w.ref === ref)?.box;
    // 30: room for the title bar above.
    const fits = (this.place?.screens ?? []).some((s) => {
      const [l, t, r, b] = (s.working ?? s.rect).split(",").map(Number);
      return box && box.left >= l && box.top >= t + 30 && box.left + box.width <= r && box.top + box.height <= b;
    });
    if (fits) this.show();
    else this.enqueue(() => this.#moveStacksTo(this.place ?? { x: 0, y: 0 }));
  }

  /** The stack has a new place (STA-9), from a script: move the window. */
  #placeNativeWindow() {
    if (!this.nativeStack || !this.place) return;
    const { left, top } = this.corner;
    if (`${left},${top}` === this.nativePlace) return;
    this.nativePlace = `${left},${top}`;
    globalThis.ipc.postMessage(`place\n${left}\n${top}`);
    // The program tells of each place on the way, late. Once the window has
    // settled, the stack takes where it is, as the system may not allow all.
    clearTimeout(this.placing);
    this.placing = setTimeout(() => {
      this.placing = null;
      this.#followNativePlace();
    }, 500);
  }

  /** The person moved the real window: its stack moves, with `moveStack`. */
  #followNativePlace() {
    if (!this.nativeStack || !this.place || this.placing) return;
    this.enqueue(() => (this.placing ? null : this.#moveStacksTo(this.place)));
  }

  /**
   * Put the native app's stack at this place on the screen. The other stacks
   * shown in its window move along with it.
   */
  async #moveStacksTo({ x, y }) {
    const view = this.host.view();
    const corner = cornerOf(withoutNativeFrame(view, this.nativeStack, !!this.native?.menus), this.nativeStack);
    if (!corner) return;
    // Agreed before its handlers run, as for the size.
    this.nativePlace = `${x},${y}`;
    const [dx, dy] = [x - corner.left, y - corner.top];
    if (!dx && !dy) return;
    for (const w of Object.values(view.windows ?? {})) await this.host.moveWindow(w.ref, shift(w.rect, dx, dy));
  }

  /**
   * The native app's stack has a new size (STA-8), from a script or at the
   * start: ask for a real window just as big, with the stack's title.
   */
  #fitNativeWindow(view) {
    if (!this.nativeStack) return;
    const w = Object.values(view.windows ?? {}).find((w) => w.ref === this.nativeStack);
    const frame = [...this.view.querySelectorAll(".xt-window")].find((f) => f.dataset.ref === this.nativeStack);
    if (!w || !frame || sizeOf(w.rect) === this.nativeSize) return;
    this.nativeSize = sizeOf(w.rect);
    const [width, height] = [frame.offsetWidth, frame.offsetHeight];
    const ask = (extra) => globalThis.ipc.postMessage(`fit\n${document.title}\n${width}\n${height + extra}`);
    // The system may give another size, such as the most the screen has room
    // for: once it has settled, the stack takes what there is.
    const settle = (then) => {
      clearTimeout(this.fitting);
      this.fitting = setTimeout(() => {
        this.fitting = null;
        then();
      }, 500);
    };
    ask(0);
    settle(() => {
      // A menu bar inside the window (STA-6, Linux) takes some of its height,
      // as much as the system's theme likes. Ask for what is missing, once.
      const missing = this.native?.menus === "window" ? height - innerHeight : 0;
      if (missing > 0) {
        ask(missing);
        settle(() => this.#followNativeWindow());
      } else this.#followNativeWindow();
    });
  }

  /** What the page tells the engine about the system (LIB-4, DAT-6, THM-3). */
  systemInfo() {
    return {
      ...(this.maxUserLevel ? { maxUserLevel: this.maxUserLevel } : {}),
      appearance: this.darkQuery.matches ? "dark" : "light",
      // The browser's time zone, in seconds east of UTC (DAT-6).
      utcOffset: String(-new Date().getTimezoneOffset() * 60),
      fontNames: this.fonts.join("\n"),
      // The IDE's folders (IDE-2): files written there are kept between visits.
      "folder.preferences": KEPT_FOLDERS.preferences,
      "folder.support": KEPT_FOLDERS.support,
      ...this.#systemColors(),
    };
  }

  /**
   * Measure the browser's system colors in light and in dark: a hidden
   * element takes each color under each color-scheme, and its computed
   * `rgb(...)` becomes `r,g,b[,a]` for the engine, as
   * `color.<role>.<light|dark>`.
   */
  #systemColors() {
    const info = {};
    const probe = document.createElement("span");
    probe.hidden = true;
    document.body.append(probe);
    for (const scheme of ["light", "dark"]) {
      probe.style.colorScheme = scheme;
      for (const [role, name] of Object.entries(SYSTEM_COLORS)) {
        if (!CSS.supports("color", name)) continue;
        probe.style.color = name;
        const m = /rgba?\(([^)]+)\)/.exec(getComputedStyle(probe).color);
        if (!m) continue;
        const parts = m[1].split(/[\s,/]+/).filter(Boolean).map(Number);
        if (parts.length < 3 || parts.some((n) => !Number.isFinite(n))) continue;
        const rgb = parts.slice(0, 3).map((n) => Math.round(n));
        if (parts.length > 3 && parts[3] < 1) rgb.push(Math.round(parts[3] * 255));
        info[`color.${role}.${scheme}`] = rgb.join(",");
      }
    }
    probe.remove();
    return info;
  }

  /** Can the person let this page list all their fonts? */
  get canAskForFonts() {
    return canListFonts();
  }

  /** List every installed font; the browser asks the person first. */
  async useInstalledFonts() {
    const names = await listFonts();
    this.setFonts(names);
    return names.length;
  }

  setFonts(names) {
    if (!names?.length) return;
    this.fonts = names;
    if (this.host) this.enqueue(() => this.host.updateHostInfo(this.systemInfo()));
  }

  #onScreen(rect) {
    return shift(rect, this.corner.left, this.corner.top);
  }

  /** What the drawn screen asks of the engine (backend.mjs). */
  #cardEvents() {
    const quietly = (job) => {
      try {
        return job();
      } catch {
        // The engine isn't ready yet.
        return undefined;
      }
    };
    return {
      send: (ref, message, args = []) => {
        const sent = this.doubled(ref, message);
        // A mouse message nothing on the message path handles isn't sent
        // (EVT-12): no job in the queue, and no redraw after it.
        if (QUIET_UNHEARD.has(sent) && quietly(() => this.host.heard(ref, sent)) === false) return Promise.resolve();
        return this.enqueue(() => this.host.sendEvent(ref, sent, args));
      },
      // Would anything hear the message (EVT-12)? True if it can't tell.
      heard: (ref, message) => quietly(() => this.host.heard(ref, message)) !== false,
      // Edit mode (EDM-4): whether something was under the pointer.
      edit: async (op, ref, data) => {
        let hit = null;
        await this.enqueue(async () => (hit = await this.host.edit(op, ref, data)));
        return hit;
      },
      // What a paint stroke so far paints (PNT-15): just asked, nothing runs.
      paintPreview: (ref, points) => quietly(() => this.host.paintPreview(ref, points)) ?? null,
      editPreview: (op, ref, data) => quietly(() => this.host.editPreview(op, ref, data)) ?? [],
      pathPreview: (ref, data) => quietly(() => this.host.pathPreview(ref, data)) ?? {},
      // What a player plays (PRT-11): a picked or written file as a blob.
      mediaUrl: (name) => (this.native?.has(name) ? this.native.mediaUrl(name) : this.library.mediaUrl(name)),
      focus: (ref) => this.enqueue(() => this.host.focusWindow(ref)),
      // Drawn places are in the window; the engine's are on the screen.
      move: (ref, rect) => this.enqueue(() => this.host.moveWindow(ref, this.#onScreen(rect))),
      close: (ref) => this.enqueue(() => this.host.closeWindow(ref)),
      resize: (ref, rect) => this.enqueue(() => this.host.resizeWindow(ref, this.#onScreen(rect))),
      minimize: (ref) => this.enqueue(() => this.host.minimizeWindow(ref)),
      restore: (ref) => this.enqueue(() => this.host.restoreWindow(ref)),
      pick: (ref, item) => this.enqueue(() => this.host.chooseMenuItem(ref, item)),
      // Drag and drop (DRG-2).
      drag: (ref, op, data) => quietly(() => this.host.drag(op, ref, data)) ?? { accept: false, action: "copy" },
      // What was dropped: files go into the page's file list (as if
      // picked, so url "file:..." reads them), text and HTML as they are.
      dropData: async (transfer) => {
        const names = [];
        for (const file of transfer.files ?? []) {
          const bytes = new Uint8Array(await file.arrayBuffer());
          this.library.addPicked(file.name, new TextDecoder().decode(bytes), bytes);
          names.push(file.name);
        }
        const data = {};
        if (names.length) data.files = names.join("\n");
        const text = transfer.getData("text/plain");
        if (text) data.text = text;
        const html = transfer.getData("text/html");
        if (html) data.html = html;
        return data;
      },
      // The pointer's place: just told to the engine, nothing runs (EVT-2).
      pointer: (x, y, down, click, extra) => {
        const { left, top } = this.corner;
        const at = { ...extra, sx: extra.sx + left, sy: extra.sy + top };
        return quietly(() => this.host.setPointer(x, y, down, click, at));
      },
      // An image's SVG as pixels (DRW-4): just told to the engine.
      pixels: (ref, data) => quietly(() => this.host.setPixels(ref, data)),
      // A press in a list field (LFD-4): its lines are chosen and its
      // selectionChanged runs; answers whether it was a list field's.
      listClick: (ref, line, extend, toggle) =>
        this.enqueue(() => this.host.listClick(ref, line, extend, toggle)),
      // A table's cell entered or left (TBL-9): openCell, or its text put
      // in and closeCell.
      cellEvent: (ref, row, column, text) =>
        this.enqueue(() => this.host.cellEvent(ref, row, column, text)),
      // A click in a field's text: just told to the engine (EVT-5).
      clickChar: (ref, index) => quietly(() => this.host.setClickChar(ref, index)),
      // The person's selection in a field: just told to the engine (SEL-2).
      // The person scrolled a field: just told to the engine (SCL-2).
      scrolled: (ref, x, y) => quietly(() => this.host.setFieldScroll(ref, x, y)),
      selection: (ref, start, end) => quietly(() => this.host.setSelection(ref, start, end)),
      // A key in a field: run its handlers, then say whether to type it
      // (EVT-1).
      key: (ref, message, args) =>
        this.enqueue(async () => {
          await this.host.sendEvent(ref, message, args);
          return this.host.eventPassed();
        }),
      set: (ref, name, value) => {
        try {
          this.host.setProperty(ref, name, value);
        } catch (e) {
          this.onError(e);
        }
      },
    };
  }

  /**
   * Keys outside fields (KEY-2): the arrow keys send arrowKey, Return
   * sends returnKey, and a typed character sends keyDown, to the current
   * card of the front window. Not while typing in an editor, a dialog, or
   * a field, and not with Command or Control (menu shortcuts).
   */
  #held = new Set();
  #keysSent = "";

  /**
   * Keep the engine told which keys are held (KEY-4). As in LiveCode, the
   * commandKey is Command on macOS and Control elsewhere. `null` (the
   * window lost focus) lets go of everything.
   */
  #trackKeys(e) {
    if (e === null) this.#held.clear();
    else if (e.type === "keydown" && e.code) this.#held.add(keyCode(e));
    else if (e.type === "keyup") this.#held.delete(keyCode(e));
    const mac = /Mac|iPhone|iPad/.test(navigator.platform ?? "");
    const keys = {
      shift: !!e?.shiftKey,
      option: !!e?.altKey,
      command: !!(mac ? e?.metaKey : e?.ctrlKey),
      control: !!e?.ctrlKey,
      capsLock: !!e?.getModifierState?.("CapsLock"),
      keys: [...this.#held],
    };
    const text = JSON.stringify(keys);
    if (text === this.#keysSent || !this.host) return;
    this.#keysSent = text;
    try {
      this.host.setKeys(keys);
    } catch {
      // The engine isn't ready yet.
    }
  }

  #keyOutsideFields(e) {
    if (!this.host || e.altKey || e.metaKey || e.ctrlKey || e.isComposing) return;
    if (e.target.closest?.("textarea, input, select, dialog, [contenteditable]")) return;
    const arrows = { ArrowLeft: "left", ArrowRight: "right", ArrowUp: "up", ArrowDown: "down" };
    let message;
    let args = [];
    if (arrows[e.key]) [message, args] = ["arrowKey", [arrows[e.key]]];
    else if (e.key === "Enter") message = "returnKey";
    // In edit mode they delete what is selected (EDM-10).
    else if (e.key === "Backspace") message = "backspaceKey";
    else if (e.key === "Delete") message = "deleteKey";
    else if (e.key.length === 1) [message, args] = ["keyDown", [e.key]];
    else return;
    this.#toFrontCard(e, message, args);
  }

  /** Send a key's message to the current card of the front window. */
  #toFrontCard(e, message, args = []) {
    let card;
    try {
      // `top` comes as true (the view's JSON turns "true" into a boolean).
      const front = Object.values(this.host.view().windows ?? {}).find((w) => w.top === true || w.top === "true");
      card = front?.card?.ref;
    } catch {
      return;
    }
    if (!card) return;
    e.preventDefault();
    this.enqueue(() => this.host.sendEvent(card, message, args));
  }

  /**
   * Menu shortcuts (MNU-13): Command on macOS, Control elsewhere, plus the
   * item's letter, chooses it from the front window's menubar.
   */
  #menuShortcut(e) {
    // The system's own menus have their shortcuts (STA-6).
    if (!this.host || this.native?.menus || e.altKey || !(e.metaKey || e.ctrlKey)) return;
    if (this.ignoreKeysFrom && e.target === this.ignoreKeysFrom) return;
    let found = null;
    try {
      found = findShortcut(this.host.view(), e.key);
    } catch {
      return;
    }
    if (found) {
      e.preventDefault();
      this.events.pick(found.ref, found.choice);
      return;
    }
    // Undo, when no menu item has the shortcut and no text is being typed:
    // a field has its own undo (EDM-10).
    const typing = e.target.closest?.("textarea, input, select, dialog, [contenteditable]");
    if (e.key.toLowerCase() === "z" && !e.shiftKey && !typing) this.#toFrontCard(e, "undoKey");
  }
}

/**
 * The screens for `the screenRects` and `the working screenRects` (WIN-4).
 * Where the program can't tell what the system keeps for itself (Windows),
 * the browser knows it for the screen this page is on.
 */
export function screenInfo(screens, here = globalThis.screen) {
  const working = ({ rect, working }) => {
    if (working) return working;
    const [l, t, r, b] = rect.split(",").map(Number);
    const { availLeft = 0, availTop = 0, availWidth = 0, availHeight = 0 } = here ?? {};
    const inside = availLeft >= l && availTop >= t && availLeft + availWidth <= r && availTop + availHeight <= b;
    return inside && availWidth && availHeight
      ? [availLeft, availTop, availLeft + availWidth, availTop + availHeight].join(",")
      : rect;
  };
  // Each screen's pixel scale (WIN-31); the browser's where the program
  // didn't say.
  const scale = (s) => String(s.scale || globalThis.devicePixelRatio || 1);
  return {
    screenRects: screens.map((s) => s.rect).join("\n"),
    workingScreenRects: screens.map(working).join("\n"),
    screenPixelScales: screens.map(scale).join("\n"),
  };
}

/**
 * How far each window's frame reaches past its stack's rect, for `the
 * effective rect` (WIN-16). The native app's own stack has the real window's.
 */
export function frameInfo(view, native, place) {
  const info = {};
  for (const { ref, box, content, scale = 1 } of describeWindows(view)) {
    const real = (ref === native && place?.frame ? place.frame : "0,0,0,0").split(",").map(Number);
    const left = content.left - box.left;
    const top = content.top - box.top;
    // A scaled card takes more or less of the page than its rect (WIN-32).
    const drawn = [left, top, box.width - content.width * scale - left, box.height - content.height * scale - top];
    info[`frame.${ref}`] = drawn.map((n, i) => n + real[i]).join(",");
  }
  return info;
}

function shift(rect, dx, dy) {
  const [l, t, r, b] = String(rect).split(",").map(Number);
  return [l + dx, t + dy, r + dx, b + dy].join(",");
}

/** Where a stack's window starts on the screen, or null if it isn't shown. */
function cornerOf(view, ref) {
  const box = ref ? describeWindows(view).find((w) => w.ref === ref)?.box : null;
  return box ? { left: box.left, top: box.top } : null;
}

/**
 * The view as drawn inside the native app's window (STA-9). The engine's
 * places are on the real screen: the app's own stack fills the window from
 * its corner, and the others are drawn relative to it, kept where they can be
 * seen.
 */
export function insideWindow(view, ref) {
  const all = describeWindows(view);
  const own = ref && all.find((w) => w.ref === ref);
  if (!own) return view;
  const within = (at, room) => Math.max(0, Math.min(at, room));
  const drawn = (w) => {
    const box = all.find((d) => d.ref === w.ref)?.box;
    if (!box) return w;
    const left = within(box.left - own.box.left, own.box.width - box.width);
    const top = within(box.top - own.box.top, own.box.height - box.height);
    return { ...w, rect: shift(w.rect, left - box.left, top - box.top) };
  };
  const windows = Object.fromEntries(Object.entries(view.windows).map(([k, w]) => [k, drawn(w)]));
  // Not drawn, and different after every move: without it, a window that
  // only moved isn't drawn again.
  const stack = view.stack && { ...view.stack, props: { ...view.stack.props, rect: "" } };
  return { ...view, stack, windows };
}

/** A rect's "width,height". */
function sizeOf(rect) {
  const [l, t, r, b] = String(rect).split(",").map(Number);
  return `${r - l},${b - t}`;
}

/**
 * The rect that makes a stack's frame fill the room there is, or null when it
 * does (STA-7). The frame can be taller than the stack, by a menubar. A pixel
 * either way is rounding.
 */
export function rectToFill(rect, frame, room) {
  const [l, t, r, b] = String(rect).split(",").map(Number);
  const [wider, taller] = [room[0] - frame[0], room[1] - frame[1]];
  if (!room[0] || !room[1] || (Math.abs(wider) < 2 && Math.abs(taller) < 2)) return null;
  return [l, t, Math.max(l + 1, r + wider), Math.max(t + 1, b + taller)].join(",");
}

/**
 * The view with the native app's own stack (STA-4) drawn frameless: its
 * decorations are empty and it has no resize corner in what is drawn, never in the engine, so `the
 * decorations` and a saved stack are unchanged. The same with every
 * menubar when the system shows them (STA-6).
 */
export function withoutNativeFrame(view, ref, menus = false) {
  if ((!ref && !menus) || !view?.windows) return view;
  const drawn = (w) => ({
    ...w,
    ...(w.ref === ref ? { decorations: "", resizable: false } : {}),
    ...(menus ? { menubar: undefined } : {}),
  });
  const windows = Object.fromEntries(Object.entries(view.windows).map(([k, w]) => [k, drawn(w)]));
  return { ...view, windows };
}

/**
 * A key's code for `the keysDown` (KEY-4): a character key gives its
 * character's number (lowercase), other keys the X11 key numbers LiveCode
 * reports, as remembered (Provisional: check against OXT).
 */
const SPECIAL_KEYS = {
  ShiftLeft: 65505, ShiftRight: 65506, ControlLeft: 65507, ControlRight: 65508,
  MetaLeft: 65511, MetaRight: 65512, AltLeft: 65513, AltRight: 65514, CapsLock: 65509,
  Enter: 65293, NumpadEnter: 65421, Escape: 65307, Backspace: 65288, Tab: 65289, Delete: 65535,
  ArrowLeft: 65361, ArrowUp: 65362, ArrowRight: 65363, ArrowDown: 65364,
  Home: 65360, End: 65367, PageUp: 65365, PageDown: 65366, Insert: 65379,
  F1: 65470, F2: 65471, F3: 65472, F4: 65473, F5: 65474, F6: 65475,
  F7: 65476, F8: 65477, F9: 65478, F10: 65479, F11: 65480, F12: 65481,
};

export function keyCode(e) {
  if (SPECIAL_KEYS[e.code]) return SPECIAL_KEYS[e.code];
  if (e.key?.length === 1) return e.key.toLowerCase().codePointAt(0);
  return 0;
}
