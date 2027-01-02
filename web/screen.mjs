// screen.mjs: libreXTalk running in a web page, around one screen element.
//
// The engine, its host, and everything between them and the page: events
// from the card run one at a time, timers wake the engine up, the screen
// redraws when the view changes, keys outside fields and menu shortcuts go
// to the front window, and the browser's size, light or dark setting, and
// system colors are reported to the engine. The test page (index.html) and
// standalone players (player.html) both run this, so a standalone behaves
// exactly like the page it was tried in.

import { systemDateForms } from "./dates.mjs";
import { XtEngine } from "../crates/xt-wasm/js/xt.mjs";
import { BrowserHost } from "./host.mjs";
import { PictureUrls } from "./picture-urls.mjs";
import { LoadedFonts } from "./loaded-fonts.mjs";
import { KEPT_FOLDERS } from "./library.mjs";
import { VFS_MOUNT } from "./native.mjs";
import { canListFonts, detectFonts, listFonts, mayListFonts, applyTextZoom } from "./fonts.mjs";
import { changeText, cssColor, describeMenus, describeWindows, findAccelButton, findShortcut, forgetScrolls, fullscreenRect, isNamedKey, shortcutKey, insertSnippet, isMacPlatform, isMenuMode, keyTarget, mouseButton, closeStackMenus, renderScreen, showCursor, measurePart, printPages, printPdf, snapshotPart, runInBrowserPart, popupMenu, undoText, renderMenubar, keyCode, keyMessage, keyUpMessages, modifierMessage, typeInto, QUIET_KEYS } from "./backend.mjs";
import { linkedUrl, NativeApp } from "./native.mjs";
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


/**
 * The mouse messages sent only when something on the message path handles
 * them (EVT-12): the frequent ones, whose sending does nothing else. Keys
 * (whose default needs to know if they were passed), drags, and a field's
 * messages are always sent.
 */
/** What flushEvents (EVT-24) calls the mouse's messages. */
const EVENT_KINDS = {
  mouseDown: "mouseDown", mouseDoubleDown: "mouseDown", mouseStillDown: "mouseDown",
  mouseUp: "mouseUp", mouseDoubleUp: "mouseUp", mouseRelease: "mouseUp",
};
const QUIET_UNHEARD = new Set([
  "scrollbarDrag",
  "textChanged",
  "selectionChanged",
  "mouseDown",
  "mouseUp",
  "mouseStillDown",
  "mouseEnter",
  "mouseLeave",
  "mouseRelease",
  "mouseMove",
  "mouseWithin",
  "mouseDoubleDown",
  "mouseDoubleUp",
  "mouseDownInBackdrop",
  "mouseUpInBackdrop",
]);
/** The messages with the mouse button's number (EVT-16): 1 if not given. */
const WITH_BUTTON = new Set(["mouseDown", "mouseUp", "mouseStillDown", "mouseRelease"]);
/**
 * SEL-13: a selection begun in a field's text stops at the field's edge,
 * so dragging past it doesn't go on selecting the rest of the page.
 * (A textarea keeps its selection to itself; this is for fields drawn
 * as styled text.)
 */
function keepSelectionInFields(doc) {
  doc.addEventListener("selectionchange", () => {
    const sel = doc.getSelection();
    if (!sel || sel.isCollapsed || !sel.anchorNode || !sel.focusNode) return;
    const element = (n) => (n.nodeType === 1 ? n : n.parentElement);
    const field = element(sel.anchorNode)?.closest?.(".xt-screen .xt-field");
    if (!field || field.contains(sel.focusNode)) return;
    const forward = sel.anchorNode.compareDocumentPosition(sel.focusNode) & 4; // DOCUMENT_POSITION_FOLLOWING
    sel.extend(field, forward ? field.childNodes.length : 0);
  });
}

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
   * @param {boolean} [options.allInSystemWindows] in a native app, every
   *   stack gets a system window of its own (STA-11), as the development
   *   page wants; otherwise only stacks other than the app's own do, once
   *   the app's window has one (`useNativeWindow`), as the player wants
   * @param {boolean} [options.allInOwnWindows] the same, but only where the
   *   app makes the windows itself and sets their kinds (STA-17, macOS), so
   *   the engine's own window can be hidden: the player's choice
   * @param {() => string[]} [options.debuggerStacks] for an IDE: its own
   *   stacks' names. Scripts then pause at breakpoints (DBG-2)
   * @param {boolean} [options.developing] the development page: its menus
   *   stay the system's (STA-18), and its own window, the Console, stays
   *   usable behind a modal window
   */
  constructor({
    view,
    ui,
    library,
    onError,
    onDraw,
    onEngineStop,
    ignoreKeysFrom = null,
    menubar = null,
    allInSystemWindows = false,
    allInOwnWindows = false,
    developing = false,
    debuggerStacks = null,
  }) {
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
    // FNT-6: a browser's text-only zoom is undone in stacks, and told once.
    this.#watchTextZoom(view.ownerDocument);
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
    // STA-11: in a native app, stacks get system windows of their own,
    // opened with window.open, which the app answers with a real window
    // whose web view shares this page's scripts (STA-12, STA-13). By ref:
    // { win, container, events, corner, drawn, rect, seen }. Without the
    // app, or if it won't open one, stacks are drawn in the page.
    this.systemWindows = new Map();
    // The stacks whose windows have been shown since they opened (WIN-41).
    this.shownWindows = new Set();
    this.developing = developing;
    this.debuggerStacks = debuggerStacks;
    this.allInSystemWindows = allInSystemWindows || (allInOwnWindows && !!this.native?.windows);
    // The page's numbers for its system windows, which the app knows them
    // by (STA-17).
    this.windowSeq = 0;
    // The backdrop's own system window (BDR-1), where the app makes them.
    this.backdropWindow = null;
    // A standalone whose engine window is hidden ends with its last stack.
    this.quitWithLastWindow = false;
    // Set while a standalone opens its stack, so the engine's empty first
    // stack never flashes up in a window of its own.
    this.holdSystemWindows = false;
    this.canOpenWindows = !!this.native && typeof window.open === "function";
    this.windowWatch = null;
    // STA-17: a modal stack's window, or the window an `answer` or `ask`
    // dialog shows in, keeps the others waiting until it closes: they take
    // no clicks or keys, and coming to the front gives the front back to it.
    this.modalRef = null;
    this.dialogWindow = null;
    this.blocker = null;
    if (this.canOpenWindows && ui) {
      ui.home = () => (this.#usingSystemWindows() ? this.#frontSystemDocument() : null);
      ui.onModal = (win) => {
        this.dialogWindow = win;
        this.#block();
      };
      // The player's own stack is drawn in this page, and waits too; the
      // development page's tools, editor, and console stay usable, so a
      // stuck dialog can be looked into.
      if (!developing) window.addEventListener("focus", () => this.#toBlocker(window));
    }
    if (this.native) {
      // The app's own windows tell of moves, the front, and close boxes
      // (STA-16, STA-17).
      const bySeq = (seq) => [...this.systemWindows].find(([, sys]) => sys.seq === seq);
      this.native.onWindowMoved = (seq, content) => {
        const [ref, sys] = bySeq(seq) ?? [];
        if (ref) this.#systemWindowMoved(ref, sys, content.split(",").map(Number));
      };
      this.native.onWindowFocused = (seq) => {
        const [ref, sys] = bySeq(seq) ?? [];
        if (ref) this.#systemWindowFocused(ref, sys.win);
      };
      this.native.onWindowCloseAsked = (seq) => {
        const [ref] = bySeq(seq) ?? [];
        if (ref) this.events.close(ref);
      };
      this.native.onMenu = (ref, line) => {
        this.events.pick(ref, { line });
        // What was chosen may be checked now.
        this.enqueue(() => this.#fillMenus());
      };
      this.native.onPlace = (place) => {
        this.place = place;
        this.reportScreen();
        this.#followNativePlace();
      };
    }
    // No web view menu over the stacks drawn in this page either (STA-24).
    this.view?.addEventListener?.("contextmenu", noWebMenu);
    this.queue = Promise.resolve();
    this.timer = null;
    // The stacks shown as menus in system windows of their own, and when
    // they last closed for losing the focus (MNU-28).
    this.openMenus = [];
    this.menusLeft = -Infinity;
    if (this.canOpenWindows) this.#menusTakePress(document);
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
      // WIN-51: a fullscreen stack fills the new size.
      if (this.host && this.#fullscreenStack()) {
        this.drawn = "";
        this.show();
      }
    }).observe(view);
    // A change of light or dark while the page is open: queued like a
    // click, so it never cuts into a running script (THM-6).
    this.darkQuery.addEventListener("change", () => {
      if (this.host) this.enqueue(() => this.host.updateHostInfo(this.systemInfo()));
    });
    // The keys held down, for the shiftKey, the keysDown, and the rest
    // (KEY-4): told to the engine as they change, before any handler runs.
    for (const name of ["keydown", "keyup", "pointerdown", "pointerup", "pointermove"]) {
      document.addEventListener(name, (e) => this.#trackKeys(e), true);
    }
    addEventListener("blur", () => this.#trackKeys(null));
    document.addEventListener("keydown", (e) => this.#keyOutsideFields(e));
    document.addEventListener("keyup", (e) => this.#keyUpOutsideFields(e));
    document.addEventListener("keydown", (e) => this.#menuShortcut(e));
    document.addEventListener("keydown", (e) => this.#modifierKey(e));
    this.#tellFocus(document);
    keepSelectionInFields(document);
    this.#menusFollowFocus(document);
  }

  /** Start with the engine's WebAssembly bytes. */
  async start(wasmBytes, pictures = "") {
    this.wasmBytes = wasmBytes;
    // The icons, patterns, and cursors stacks ask for by number (PIC-1).
    this.pictures = pictures;
    await this.newEngine();
    this.show();
  }

  /** A fresh engine: variables and stacks start over. */
  async newEngine() {
    const engine = await XtEngine.instantiate(this.wasmBytes);
    engine.onStop = (why) => this.onEngineStop(why);
    // PIC-1
    if (this.pictures) engine.addPictures(this.pictures);
    if (this.debuggerStacks) engine.setDebugging(this.debuggerStacks());
    forgetScrolls();
    this.shownWindows = new Set();
    // The last engine's pictures go once the page no longer shows them.
    this.host?.pictureUrls?.close();
    this.host?.loadedFonts?.close();
    this.host?.stopLoads();
    this.host?.recorder?.stop();
    this.host?.midi?.stop();
    this.host = new BrowserHost(engine, this.ui, this.library);
    this.host.pictureUrls = new PictureUrls(engine, () => this.#documents());
    this.host.loadedFonts = new LoadedFonts(engine, () => this.#documents(), () => this.enqueue(() => {}));
    this.host.browserParts = runInBrowserPart;
    this.host.measure = (part) => measurePart(this.#measuringBox(), part);
    this.host.snapshot = (what) => snapshotPart(this.#measuringBox(), this.#withFonts(what));
    this.host.print = (job) => (job.pdf ? printPdf(this.#measuringBox(), this.#withFonts(job)) : this.#print(job));
    this.host.native = this.native;
    // URL-17: news of a load may have a message to send.
    this.host.onNews = () => this.enqueue(() => this.host.tick());
    this.host.onFlush = (kind) => this.#flush(kind);
    this.host.onSleep = () => this.show({ waiting: true });
    // CUR-6: a long script that never waits still shows its cursor.
    this.host.onPause = () => this.#showCursors(this.host.engine.cursors());
    // `popup button` (MNU-30), over the stacks wherever they are drawn.
    this.host.onMenu = (menu) => popupMenu(this.#documents(), menu, this.events);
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
  doubled(ref, message, button = "1") {
    const now = performance.now();
    if (message === "mouseDown") {
      const last = this.lastClick;
      this.lastClick = null;
      // EVT-30: how soon and how near, as the stack's scripts may set.
      const [soon, near] = (last && this.host.drag("state").doubleClick) || [500, 4];
      const [x, y] = this.pointerAt ?? [0, 0];
      this.pressedAt = [x, y];
      const isNear = last && Math.abs(x - last.from[0]) <= near && Math.abs(y - last.from[1]) <= near;
      this.doubleOn = isNear && last.ref === ref && last.button === button && now - last.at < soon ? ref : null;
      return this.doubleOn ? "mouseDoubleDown" : message;
    }
    if (message === "mouseRelease") this.doubleOn = null;
    if (message === "mouseUp") {
      if (this.doubleOn === ref) {
        this.doubleOn = null;
        return "mouseDoubleUp";
      }
      this.lastClick = { ref, button, at: now, from: this.pressedAt ?? [0, 0] };
    }
    return message;
  }

  enqueue(job) {
    // A stopped engine (WEB-1) runs nothing more: its timers and events end
    // here, rather than each giving the same error.
    this.queue = this.queue
      .then(() => (this.host?.engine.stopped ? undefined : job()))
      .catch((e) => {
        this.onError(e);
        // DBG-15: the debugger hears that the script has ended.
        if (this.debuggerStacks) return this.host.tick().catch((e) => this.onError(e));
      })
      .finally(() => this.#afterRun());
    return this.queue;
  }

  /**
   * EVT-24: a job for something the person did, `kind` as flushEvents
   * names it. It is skipped if a script has flushed such events since it
   * happened: also one the browser only tells now, because the script kept
   * it busy, as an event knows when it was made. Gives undefined then.
   */
  #enqueueEvent(kind, job) {
    const at = this.#eventTime();
    return this.enqueue(() => {
      const since = Math.max(this.#flushed[kind] ?? 0, this.#flushed.all ?? 0);
      return at < since ? undefined : job();
    });
  }
  #flushed = {};

  #flush(kind) {
    const names = { all: "all", mousedown: "mouseDown", mouseup: "mouseUp", keydown: "keyDown", keyup: "keyUp", autokey: "autoKey" };
    const name = names[kind.toLowerCase()];
    if (name) this.#flushed[name] = performance.timeOrigin + performance.now();
  }

  /** When what the person is doing now happened. A system window's page
   *  counts from its own start, so times are from 1970. The browser keeps
   *  `event` in the window whose code listens, this one, also for an event
   *  in another, so the event says itself whose start it counts from. */
  #eventTime() {
    for (const doc of this.#documents()) {
      const event = doc.defaultView?.event;
      if (!event) continue;
      const at = event.view ?? event.target?.ownerDocument?.defaultView ?? event.target?.defaultView ?? doc.defaultView;
      return at.performance.timeOrigin + event.timeStamp;
    }
    return performance.timeOrigin + performance.now();
  }

  /** Put a snippet in the script last typed in (IDE-9), once the script
   *  that asks is over and the screen is drawn. */
  insertSnippet(name) {
    const asked = this.enqueue(() => {});
    asked.then(() => insertSnippet(name));
  }

  /**
   * The print dialog, in front of the stack a person is looking at: on its
   * own window where stacks have them (PRN-7). On macOS the app opens it,
   * as `window.print()` does nothing in its web view.
   */
  #print(job) {
    const windows = [...this.systemWindows.values()].filter((sys) => !sys.closing);
    const sys = windows.find((s) => s.container.ownerDocument.hasFocus()) ?? windows.at(-1);
    const byApp = this.native?.windows ? () => this.native.print(sys?.seq) : undefined;
    return printPages(sys?.container ?? this.#measuringBox(), job, byApp);
  }

  /** FNT-9: what to make a picture of, with the fonts for it. */
  #withFonts(what) {
    this.host.loadedFonts.use(this.host.engine.fonts());
    return { ...what, fontCss: (markup) => this.host.loadedFonts.css(markup) };
  }

  /** Every document stacks are drawn in: this page's and system windows'. */
  #documents() {
    return [this.view?.ownerDocument, ...[...this.systemWindows.values()].map((sys) => sys.container.ownerDocument)].filter(Boolean);
  }

  /** Undo or redo in a field, once the script that asks has finished. */
  undoText(ref, redo) {
    this.enqueue(() => {}).then(() => undoText(this.#documents(), ref, this.events, redo));
  }

  /** Change a script's text so that it can be undone (IDE-13), once the
   * script that asks has finished. */
  changeText(ref, text, before, selected) {
    this.enqueue(() => {}).then(() => changeText(this.#documents(), ref, this.events, text, before, selected));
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
   * MNU-52: the system's menu bar opens without telling the page, so its
   * menus can't be filled by their mouseDown (MNU-23). Those that handle
   * `xtFillMenu` get it when the windows change: which are open, in what
   * order, and what they are called.
   */
  #fillMenusForWindows(view) {
    if (!this.native?.menus) return;
    const windows = JSON.stringify(describeWindows(view).map(({ ref, title, iconic, top }) => [ref, title, !!iconic, !!top]));
    if (windows === this.menusFilledFor) return;
    this.menusFilledFor = windows;
    this.enqueue(() => this.#fillMenus());
  }

  async #fillMenus() {
    for (const { ref } of describeMenus(this.menuView?.menubar)) {
      if (this.host.heard(ref, "xtFillMenu")) await this.host.sendEvent(ref, "xtFillMenu");
    }
  }

  /** The system's menus for the last view, and for what has the keyboard
   *  (MNU-34). */
  #showSystemMenus() {
    if (!this.native || !this.menuView) return;
    const typing = this.#documents().some((doc) => doc.hasFocus() && isTextField(doc.activeElement));
    this.native.showMenus(this.menuView, this.nativeStack, this.#usingSystemWindows() && this.developing, typing);
  }

  /** Whether the keyboard goes to a field changes with the focus, in any
   *  window. */
  #menusFollowFocus(doc) {
    for (const name of ["focusin", "focusout"]) doc.addEventListener(name, () => setTimeout(() => this.#showSystemMenus()));
    doc.defaultView?.addEventListener("focus", () => setTimeout(() => this.#showSystemMenus()));
  }

  #showCursors(cursors) {
    for (const doc of this.#documents()) showCursor(doc, cursors, this.developing);
  }

  /**
   * Draw the screen if the view changed. `waiting`: a script is in the
   * middle of a wait, so a locked screen (SCR-1) stays as it is.
   */
  show({ waiting = false } = {}) {
    // A stopped engine (WEB-1) leaves its last drawing as it was.
    if (!this.host || this.host.engine.stopped) return;
    try {
      let { cursor, defaultCursor, toolCursor, ...full } = this.host.view();
      this.#showCursors({ cursor, defaultCursor, toolCursor });
      if (waiting && (full.lockScreen === true || full.lockScreen === "true")) return;
      if (this.#waitsForPictures(waiting)) return;
      this.menuView = full;
      this.#showSystemMenus();
      this.#fillMenusForWindows(full);
      // The page's own screen isn't needed while every stack has a system
      // window (the development page hides it), and a standalone shows
      // nothing until its stack is open.
      document.documentElement.classList.toggle("xt-system-windows", this.#usingSystemWindows() && this.allInSystemWindows);
      if (this.holdSystemWindows && this.#usingSystemWindows()) return;
      if (this.#keepOpenedBelowTop(full)) {
        ({ cursor, defaultCursor, toolCursor, ...full } = this.host.view());
        this.menuView = full;
      }
      if (this.menubar) renderMenubar(this.menubar, full, this.events);
      let bare = withoutNativeFrame(full, this.nativeStack, !!this.native?.menus);
      // STA-11: the other stacks go to system windows of their own, and the
      // page draws only the app's own stack, if it has one.
      if (this.#usingSystemWindows()) {
        this.#drawSystemWindows(bare);
        bare = onlyWindows(bare, (w) => w.ref === this.nativeStack);
      }
      this.corner = cornerOf(bare, this.nativeStack) ?? this.corner;
      // Before the window is placed: a stack over the screen has no place.
      this.#fillScreenWithNativeWindow(full);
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
      // While the app's window is on its way to the screen's size, its size
      // now says nothing.
      if (!this.growing) this.#fitFullscreen(describeWindows(view), [0, 0, this.view.clientWidth, this.view.clientHeight]);
    } catch (e) {
      this.onError(e);
    }
  }

  /**
   * IMG-23: a browser loads a Blob URL it hasn't seen in a millisecond or
   * so, but often after the next frame, so a new picture blinked as it
   * replaced the one before (a card flipped to, a stroke just painted, an
   * icon). So the last drawing stays until the new pictures have loaded.
   * Not for long: after 100 ms the screen is drawn with what there is, so
   * pictures that change faster than they load can't stop it. True if the
   * drawing waits; it is made then, from the view of that moment.
   */
  #waitsForPictures(waiting) {
    const wait = (this.pictureWait ??= { since: null, asked: false, waiting });
    wait.waiting = waiting;
    const loading = this.host.pictureUrls?.loading();
    const now = performance.now();
    if (!loading || (wait.since !== null && now - wait.since >= 100)) {
      wait.since = null;
      return false;
    }
    wait.since ??= now;
    if (!wait.asked) {
      wait.asked = true;
      const late = new Promise((done) => setTimeout(done, 110));
      Promise.race([loading, late]).then(() => {
        wait.asked = false;
        // Drawn already, by another call that found them loaded.
        if (wait.since !== null) this.show({ waiting: wait.waiting });
      });
    }
    return true;
  }

  /**
   * WIN-41: a stack that just opened never has its window's top above the
   * top of the working screenRect, where its title bar can't be reached.
   * Done before its first drawing, so nothing is seen to jump, and after
   * its opening handlers, which may have placed it. Once it is open,
   * scripts may put it anywhere. Only the IDE does this: a standalone's
   * windows open where it puts them. True if a stack was moved.
   */
  #keepOpenedBelowTop(full) {
    if (!this.developing) return false;
    const open = describeWindows(full).filter((w) => !w.iconic && !isMenuMode(w.mode));
    const opened = open.filter((w) => !this.shownWindows.has(w.ref));
    this.shownWindows = new Set(open.map((w) => w.ref));
    if (!opened.length) return false;
    const screens = this.place
      ? screenInfo(this.place.screens)
      : { workingScreenRects: `0,0,${this.view.clientWidth},${this.view.clientHeight}` };
    const system = this.#usingSystemWindows();
    let moved = false;
    for (const { ref } of opened) {
      const one = onlyWindows(full, (w) => w.ref === ref);
      // In a window of the system's, its title bar is above what is drawn.
      const real = system || ref === this.nativeStack;
      const menus = !!this.native?.menus && !system;
      const [w] = describeWindows(real ? withoutNativeFrame(one, ref, menus) : one);
      const title = real ? Number(this.#appFrame(w.mode).split(",")[1]) : 0;
      const down = roomAbove(w.box, title, screens.workingScreenRects);
      if (!down) continue;
      const [l, t, r, b] = String(Object.values(one.windows)[0].rect).split(",").map(Number);
      const rect = [l, t + down, r, b + down].join(",");
      this.host.setProperty(ref, "rect", rect);
      // Whoever placed it there can see why it isn't (WRN-1).
      const message = `Stack "${w.title}" would open with its top above the top of the working screenRect: its rect was changed from ${[l, t, r, b].join(",")} to ${rect}`;
      if (this.ui.warn) this.ui.warn({ message });
      else console.warn(`libreXTalk warning: ${message}`);
      moved = true;
    }
    return moved;
  }

  /** The title bar and edges the app gives a window of this mode, past its
   *  content: a palette's title bar may be slimmer (STA-30). */
  #appFrame(mode) {
    const { frame, paletteFrame } = this.place ?? {};
    return (mode === "palette" && paletteFrame) || frame || "0,0,0,0";
  }

  /**
   * Whether stacks get system windows now (STA-11): in a native app that
   * opens them, once the app's own window has its stack (the player), or
   * from the start (the development page).
   */
  #usingSystemWindows() {
    return this.canOpenWindows && (this.allInSystemWindows || !!this.nativeStack);
  }

  /**
   * Open, draw, and close the system windows to match the engine's open
   * stacks (STA-11, STA-16). Each is drawn as the app's own stack is,
   * frameless, with the drawing code a browser uses.
   */
  #drawSystemWindows(view) {
    // A stack's menus are the system's (STA-6), except while developing,
    // when the development environment's are, and a stack's are drawn in
    // its window (STA-18).
    const menus = !!this.native?.menus && !this.developing;
    // The app makes the windows and sets them (STA-17), or the page moves them.
    const owned = !!this.native?.windows;
    const shown = describeWindows(view).filter((w) => w.ref !== this.nativeStack && !w.iconic);
    this.openMenus = shown.filter((w) => isMenuMode(w.mode));
    const front = shown.find((w) => w.top);
    const seen = new Set();
    for (const [depth, w] of shown.entries()) {
      const one = withoutNativeFrame(
        onlyWindows(view, (x) => x.ref === w.ref),
        w.ref,
        menus,
      );
      const drawn = describeWindows(one)[0];
      if (!drawn) continue;
      let sys = this.systemWindows.get(w.ref);
      // The person closed it, and the engine hasn't heard yet: tell it,
      // and open no new one now (STA-16).
      if (sys?.win.closed && !sys.closing) {
        this.systemWindows.delete(w.ref);
        this.events.close(w.ref);
        continue;
      }
      // In an app that makes the windows, only one opened for it can have a
      // palette's slim title bar, or be torn off to become one (STA-30).
      const panel = owned && (w.mode === "palette" || isMenuMode(w.mode));
      if (sys && panel && !sys.panel && !sys.win.closed) {
        sys.closing = true;
        this.native.closeStackWindow(sys.seq);
        sys.win.close();
        sys = null;
      }
      if (!sys || sys.win.closed) {
        sys = this.#openSystemWindow(w.ref, drawn, panel);
        // The app wouldn't open one: draw every stack in the page again.
        if (!sys) {
          this.canOpenWindows = false;
          return;
        }
      }
      seen.add(w.ref);
      // How far to the front it is, for a drag over windows that overlap
      // (DRG-9): the engine's order, and the system keeps palettes above.
      sys.depth = depth + (panel ? shown.length : 0);
      sys.corner = { left: drawn.box.left, top: drawn.box.top };
      // A menubar drawn in the window sits above the card.
      sys.above = drawn.box.height - drawn.content.height;
      // A script moved or resized the stack: the window follows, as far
      // as the system lets it.
      let rect = `${drawn.box.left},${drawn.box.top},${drawn.box.width},${drawn.box.height}`;
      // WIN-53: over the whole of the screen it is on, which the app sees to.
      sys.full = owned && !!w.fullscreen;
      if (sys.full) {
        const [l, t, r, b] = this.#screenOf(drawn.content);
        rect = `${l},${t},${r - l},${b - t}`;
        sys.corner = { left: l, top: t };
        sys.rect = rect;
        this.#tellApp(sys, { kind: "fullscreen", hides: false, title: w.title, content: rect, resizable: false });
        this.#fitFullscreen([drawn], [l, t, r, b], (at) => at);
      } else if (owned) {
        sys.rect = rect;
        // A menu has no title bar and is above the others (MNU-28).
        const kind = isMenuMode(w.mode) ? "menu" : w.mode === "palette" || w.mode === "modal" ? w.mode : "normal";
        // How the person may resize it (WIN-20): the system stops the drag
        // at the stack's limits. They are the card's; a menubar drawn in
        // the window adds to its height.
        // The stack's own, not the frameless copy's, which has no resize
        // edges of its own to draw.
        const { minWidth, minHeight, maxWidth, maxHeight } = w.limits;
        // 0 is no limit; so is the engine's largest size, 65535.
        const wide = (n) => (n > 0 && n < 65535 ? n : 0);
        const tall = (n) => (wide(n) ? n + sys.above : 0);
        const limits = [wide(minWidth), tall(minHeight), wide(maxWidth), tall(maxHeight)].join(",");
        // WIN-57: the app hides a palette while another program is in front,
        // unless the hidePalettes is set to false.
        this.#tellApp(sys, { kind, hides: false, ...(w.system || w.hides === false ? { floats: true } : {}), title: w.title, content: rect, resizable: !!w.resizable, limits });
      } else if (rect !== sys.rect) {
        // The window was just opened there; later, a script moved it.
        const moved = sys.rect !== "";
        sys.rect = rect;
        if (moved) {
          // The system's sizes and places include its frame.
          const { outerWidth: ow, outerHeight: oh, innerWidth: iw, innerHeight: ih } = sys.win;
          const [fw, fh] = [Math.max(0, ow - iw), Math.max(0, oh - ih)];
          try {
            sys.win.moveTo(drawn.box.left, drawn.box.top - fh);
            sys.win.resizeTo(drawn.box.width + fw, drawn.box.height + fh);
          } catch {
            // Not every system lets a page move its windows.
          }
        }
      }
      // The window's frame, for `the effective rect` (WIN-16): its title bar
      // and edges, and a menubar drawn above the card. The app's windows
      // have the same title bar as its own, or a palette's; a browser's are
      // what its outer size has past its inner one.
      let real = [0, 0, 0, 0];
      if (isMenuMode(w.mode)) {
        real = [0, 0, 0, 0];
      } else if (owned) {
        real = this.#appFrame(w.mode).split(",").map(Number);
      } else {
        const { outerWidth: ow, outerHeight: oh, innerWidth: iw, innerHeight: ih } = sys.win;
        real = [0, Math.max(0, oh - ih), Math.max(0, ow - iw), 0];
      }
      const frame = [real[0], real[1] + sys.above, real[2], real[3]].join(",");
      if (frame !== sys.frame) {
        sys.frame = frame;
        this.host.setHostInfo({ [`frame.${w.ref}`]: frame });
      }
      if (sys.win.document.title !== w.title) sys.win.document.title = w.title;
      sys.win.document.documentElement.className = document.documentElement.className;
      const inside = insideWindow(one, w.ref);
      // A fullscreen card is drawn to fit its window, not only its stack.
      const room = sys.full ? `${sys.win.innerWidth},${sys.win.innerHeight}` : "";
      const json = JSON.stringify(inside) + room;
      if (json !== sys.drawn) {
        sys.drawn = json;
        renderScreen(sys.container, inside, sys.events);
      }
      // A script brought this stack to the front (`go`, `toplevel`): so does
      // the system, if it lets a page do that.
      if (w === front && this.frontSystemWindow !== w.ref) {
        this.frontSystemWindow = w.ref;
        if (!sys.win.document.hasFocus()) sys.win.focus();
      }
    }
    if (!front) this.frontSystemWindow = null;
    // The modal stack in front of the others, if any (describeWindows puts
    // it last).
    this.modalRef = shown.findLast((w) => w.mode === "modal" && seen.has(w.ref))?.ref ?? null;
    // Stacks closed or hidden: their windows go.
    for (const [ref, sys] of this.systemWindows) {
      if (seen.has(ref)) continue;
      this.systemWindows.delete(ref);
      sys.closing = true;
      if (owned) this.native.closeStackWindow(sys.seq);
      sys.win.close();
    }
    if (owned) this.#drawBackdrop(view);
    this.#block();
    if (!owned) this.#watchSystemWindows();
    // A standalone whose last stack has closed has ended (a hidden or
    // minimized stack is still open).
    if (this.quitWithLastWindow && !Object.keys(view?.windows ?? {}).length) this.native?.quit();
  }

  /**
   * Where text is measured (MSR-1): the page's screen, or, while it isn't
   * shown (every stack in a system window of its own, STA-19), a hidden
   * card of the page's that is still laid out: in a box with no layout,
   * text has no width.
   */
  #measuringBox() {
    if (this.view.getClientRects().length) return this.view;
    let box = document.getElementById("xt-measuring");
    if (!box) {
      box = document.createElement("div");
      box.id = "xt-measuring";
      box.setAttribute("aria-hidden", "true");
      box.style.cssText = "position: fixed; left: 0; top: 0; visibility: hidden; pointer-events: none;";
      const card = document.createElement("div");
      card.className = "xt-card";
      box.append(card);
      document.body.append(box);
    }
    return box;
  }

  /** Tell the app what one of its windows is now, if that changed. */
  #tellApp(sys, about) {
    const text = JSON.stringify(about);
    if (text === sys.told) return;
    sys.told = text;
    this.native.stackWindow({ seq: sys.seq, asked: sys.asked, ...about });
  }

  /**
   * The backdrop (BDR-1) in a system window of its own, covering the main
   * screen below the menu bar, which the app keeps behind every other
   * window. A click on it is sent to the current card as
   * `mouseDownInBackdrop` and `mouseUpInBackdrop`. BDR-2: the app hides it
   * while another program is in front, if the hideBackdrop says so.
   */
  #drawBackdrop(view) {
    const screen = this.place?.screens?.[0];
    const back = this.backdropWindow;
    if (!view?.backdrop || !screen) {
      if (back) {
        this.backdropWindow = null;
        this.native.closeStackWindow(back.seq);
        back.win.close();
      }
      return;
    }
    const [l, t, r, b] = screen.rect.split(",").map(Number);
    const top = Math.max(t, Number((screen.working ?? screen.rect).split(",")[1]) || t);
    const box = { left: l, top, width: r - l, height: b - top };
    let sys = back;
    if (!sys || sys.win.closed) {
      let win = null;
      try {
        win = window.open("about:blank", "", `left=${box.left},top=${box.top},width=${box.width},height=${box.height}`);
      } catch {
        win = null;
      }
      if (!win) return;
      win.document.body.style.cssText = "margin: 0; height: 100vh;";
      sys = { win, seq: ++this.windowSeq, asked: `${box.left},${box.top},${box.width},${box.height}`, told: "", card: "" };
      const send = (message) => (e) => sys.card && this.events.send(sys.card, message, [String(mouseButton(e))]);
      win.document.addEventListener("mousedown", send("mouseDownInBackdrop"));
      win.document.addEventListener("mouseup", send("mouseUpInBackdrop"));
      this.backdropWindow = sys;
    }
    sys.card = view.card?.ref ?? this.host?.view()?.card?.ref ?? "";
    sys.win.document.body.style.background = cssColor(view.backdrop);
    const hides = view.hideBackdrop === true || view.hideBackdrop === "true";
    this.#tellApp(sys, { kind: "backdrop", hides, title: "", content: sys.asked });
  }

  /**
   * The front system window is the front stack (STA-15), but not while a
   * modal window keeps the others waiting (STA-17).
   */
  #systemWindowFocused(ref, win) {
    // A window the page has closed, or one opened again since, can still
    // report its focus late: its stack may be closed by now.
    if (this.systemWindows.get(ref)?.win !== win) return;
    // A menu in front isn't the stack being worked on (MNU-28).
    if (this.openMenus.some((w) => w.ref === ref)) return;
    if (this.#toBlocker(win)) return;
    this.frontSystemWindow = ref;
    this.events.focus(ref);
  }

  /** Is this stack, in a system window, shown as a menu (MNU-28)? */
  #isMenuWindow(ref) {
    return this.openMenus.some((w) => w.ref === ref) && this.systemWindows.has(ref);
  }

  /** A menu's window lost the focus, to no other menu: the menus close. */
  #leftMenu(ref) {
    if (!this.#isMenuWindow(ref)) return;
    // A new window loses the focus for an instant as the app takes its
    // title bar away: that isn't the person leaving.
    if (performance.now() - this.systemWindows.get(ref).openedAt < 500) return;
    const inMenu = this.openMenus.some((w) => this.systemWindows.get(w.ref)?.win.document.hasFocus());
    if (inMenu) return;
    this.menusLeft = performance.now();
    closeStackMenus(this.openMenus, this.events);
  }

  /**
   * A press in a window that isn't a menu, with menus open in windows of
   * their own, only closes them: what it is on isn't pressed (MNU-28), as
   * the page's shade does where the menus are drawn in it. The menu may
   * have closed an instant before, as it lost the focus to this press.
   */
  #menusTakePress(doc, ref = null) {
    let taken = false;
    const take = (e) => {
      if (e.type === "pointerdown") {
        const open = this.openMenus.some((w) => this.systemWindows.has(w.ref));
        const justLeft = performance.now() - this.menusLeft < 250;
        taken = (open || justLeft) && !this.#isMenuWindow(ref);
        this.menusLeft = -Infinity;
        if (taken) closeStackMenus(this.openMenus, this.events);
      }
      if (!taken) return;
      e.preventDefault();
      e.stopImmediatePropagation();
    };
    for (const name of ["pointerdown", "mousedown", "pointerup", "mouseup", "click"]) {
      doc.addEventListener(name, take, true);
    }
  }

  /**
   * The person moved or resized a stack's system window (STA-16): the
   * stack follows, with `moveStack` or `resizeStack`. `content` is where
   * the window's content is now: left, top, width, height.
   */
  #systemWindowMoved(ref, sys, [l, t, w, h]) {
    const now = `${l},${t},${w},${h}`;
    if (now === sys.rect || sys.full) return;
    const [, , ew, eh] = sys.rect.split(",").map(Number);
    sys.rect = now;
    // The app's window is here now: the page tells the app again where the
    // stack is, even when that is where it told it last (the Tools palette
    // fitting itself back to its tools). The app doesn't move a window to
    // a place it just reported (STA-16).
    sys.told = "";
    // The stack's rect is its card: below any menubar in the window.
    const above = sys.above ?? 0;
    const rect = `${l},${t + above},${l + w},${t + h}`;
    // A drag reports many places: the engine takes only the latest one
    // waiting, so its geometry (GEO-1) isn't worked out for each step and
    // the window doesn't lag behind the drag.
    const waiting = sys.pending;
    sys.pending = { rect, resized: (sys.pending?.resized ?? false) || ew !== w || eh !== h };
    if (waiting) return;
    this.enqueue(async () => {
      // The places the app sent while the last one was worked out are still
      // on their way here: they come first, or each would be worked out in
      // turn, and a stack slower than the mouse (the Tools palette) would
      // fall further behind the longer the drag.
      await new Promise((done) => after(0, done));
      const { rect: latest, resized } = sys.pending;
      sys.pending = null;
      return resized ? this.host.resizeWindow(ref, latest) : this.host.moveWindow(ref, latest);
    });
  }

  /**
   * The document of the front stack's system window, where a dialog shows
   * (STA-17), or this page's when the front stack is drawn here.
   */
  #frontSystemDocument() {
    const sys = this.systemWindows.get(this.frontSystemWindow);
    return sys && !sys.win.closed ? sys.win.document : document;
  }

  /**
   * While a dialog or a modal stack is open, every other window waits for
   * it (STA-17), as the drawn windows behind a modal one do (WIN-11): the
   * system windows and the page's own stack take no clicks or keys. The
   * system's frames still move them, as an app-modal dialog allows.
   */
  #block() {
    const modal = this.dialogWindow ?? this.systemWindows.get(this.modalRef)?.win ?? null;
    this.blocker = modal && !modal.closed ? modal : null;
    for (const sys of this.systemWindows.values()) {
      sys.container.inert = !!this.blocker && sys.win !== this.blocker;
    }
    // The app's own stack, drawn in this page (the player's).
    this.view.inert = !!this.blocker && this.blocker !== window;
  }

  /**
   * A window that waits for a modal one came to the front: the modal one
   * goes in front again (STA-17). Returns whether it did.
   */
  #toBlocker(win) {
    if (!this.blocker || this.blocker === win || this.blocker.closed) return false;
    this.blocker.focus();
    return true;
  }

  /**
   * A system window for a stack, at the stack's place and size (STA-11),
   * with the page's styles and the same events as the page, or null if the
   * app won't open one.
   */
  #openSystemWindow(ref, drawn, panel = false) {
    const { left, top, width, height } = drawn.box;
    let win = null;
    // The app hears this before it is asked for the window.
    if (panel) this.native.nextWindowIsPanel();
    try {
      win = window.open("about:blank", "", `left=${left},top=${top},width=${width},height=${height}`);
    } catch {
      win = null;
    }
    if (!win) return null;
    const doc = win.document;
    // The page's stylesheets (inlined in a one-file page) and fonts.
    for (const el of document.querySelectorAll('style, link[rel="stylesheet"]')) {
      doc.head.append(doc.importNode(el, true));
    }
    doc.body.style.cssText = "margin: 0; overflow: hidden; background: var(--desk);";
    const container = doc.createElement("div");
    container.style.cssText = "position: fixed; inset: 0; overflow: hidden;";
    doc.body.append(container);
    const sys = {
      win,
      panel,
      container,
      corner: { left, top },
      drawn: "",
      rect: "",
      seen: "",
      closing: false,
      // How the app knows it (STA-17): the page's number for it, and where
      // it was asked for.
      seq: ++this.windowSeq,
      openedAt: performance.now(),
      asked: `${left},${top},${width},${height}`,
      told: "",
    };
    // The page's events, but the pointer's place is on this window.
    sys.events = {
      ...this.events,
      // A menu's window follows its strip as it is torn off (MNU-29).
      dragWindow: (dragged, dx, dy, done) => {
        sys.dragFrom ??= sys.rect.split(",").map(Number);
        const [l, t, w, h] = sys.dragFrom;
        if (done) sys.dragFrom = null;
        this.#systemWindowMoved(dragged, sys, [l + dx, t + dy, w, h]);
      },
      pointer: (x, y, down, click, extra) => {
        const at = { ...extra, sx: extra.sx + sys.corner.left, sy: extra.sy + sys.corner.top };
        this.pointerAt = [at.sx, at.sy];
        try {
          return this.host.setPointer(x, y, down, click, at);
        } catch {
          return undefined;
        }
      },
    };
    // WIN-53: the app has made it as large as the screen, or it isn't yet.
    win.addEventListener("resize", () => sys.full && this.show());
    // The front system window is the front stack (STA-15).
    win.addEventListener("focus", () => this.#systemWindowFocused(ref, win));
    // A menu closes when the person goes elsewhere (MNU-28).
    win.addEventListener("blur", () => setTimeout(() => this.#leftMenu(ref)));
    this.#menusTakePress(doc, ref);
    // Keys, as in the page (KEY-2, KEY-4, MNU-13).
    for (const name of ["keydown", "keyup", "pointerdown", "pointerup", "pointermove"]) {
      doc.addEventListener(name, (e) => this.#trackKeys(e), true);
    }
    win.addEventListener("blur", () => this.#trackKeys(null));
    doc.addEventListener("keydown", (e) => this.#keyOutsideFields(e));
    doc.addEventListener("keyup", (e) => this.#keyUpOutsideFields(e));
    doc.addEventListener("keydown", (e) => this.#menuShortcut(e));
    doc.addEventListener("keydown", (e) => this.#modifierKey(e));
    this.#tellFocus(doc);
    keepSelectionInFields(doc);
    this.#menusFollowFocus(doc);
    // No web view menu (Reload, Inspect) over a stack (STA-24).
    doc.addEventListener("contextmenu", noWebMenu);
    this.systemWindows.set(ref, sys);
    return sys;
  }

  /**
   * The person moves, resizes, and closes system windows with the
   * system's own frame (STA-16): the page looks twice a second, as a page
   * hears of no move, and tells the engine, which sends `moveStack`,
   * `resizeStack`, or `closeStackRequest` as it does for a drawn window.
   */
  #watchSystemWindows() {
    if (this.windowWatch || !this.systemWindows.size) return;
    this.windowWatch = setInterval(() => {
      if (!this.systemWindows.size) {
        clearInterval(this.windowWatch);
        this.windowWatch = null;
        return;
      }
      for (const [ref, sys] of this.systemWindows) {
        if (sys.win.closed) {
          this.systemWindows.delete(ref);
          // Closed by the person: the stack closes, or, if a script won't
          // let it, opens a new window at the next redraw.
          if (!sys.closing) this.events.close(ref);
          continue;
        }
        const { screenX: x, screenY: y, innerWidth: w, innerHeight: h, outerHeight: oh } = sys.win;
        // The content's corner: below the system's title bar.
        const [l, t] = [x, y + Math.max(0, oh - h)];
        const now = `${l},${t},${w},${h}`;
        // Only once the window has kept still for a look (not during a
        // drag), and only if it isn't where the engine put it.
        const still = now === sys.seen;
        sys.seen = now;
        if (still) this.#systemWindowMoved(ref, sys, [l, t, w, h]);
      }
    }, 500);
  }

  /** Whether every stack is in a window the app made (STA-17): then the
   *  engine's own window can be hidden. */
  inOwnWindows() {
    return !!this.native?.windows && this.#usingSystemWindows() && this.systemWindows.size > 0;
  }

  reportScreen() {
    // With every stack in a system window the page's screen is hidden:
    // the main screen's size, then.
    const [l, t, r, b] = (this.place?.screens?.[0]?.rect ?? "").split(",").map(Number);
    const hidden = !this.view.clientWidth && this.place && r > l;
    if (hidden) this.host?.setScreen(r - l, b - t);
    else this.host?.setScreen(this.view.clientWidth, this.view.clientHeight);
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
    if (!this.nativeStack || this.fitting || this.nativeFull) return;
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
    if (!this.nativeStack || !this.place || this.nativeFull) return;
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

  /** The app's own stack covers the screen (WIN-53): so does its window. */
  #fillScreenWithNativeWindow(view) {
    const own = this.nativeStack && Object.values(view.windows ?? {}).find((w) => w.ref === this.nativeStack);
    const on = !!own && String(own.fullscreen) === "true";
    if (on === !!this.nativeFull) return;
    this.nativeFull = on;
    this.native?.engineFullscreen(on);
    clearTimeout(this.growing);
    this.growing = setTimeout(() => {
      this.growing = null;
      this.drawn = "";
      this.show();
    }, 500);
  }

  /** The screen a rect is on, by its middle, else the main one (WIN-53). */
  #screenOf({ left, top, width, height }) {
    const [x, y] = [left + width / 2, top + height / 2];
    const all = (this.place?.screens ?? []).map((s) => s.rect.split(",").map(Number));
    return all.find(([l, t, r, b]) => x >= l && x < r && y >= t && y < b) ?? all[0] ?? [0, 0, screen.width, screen.height];
  }

  /** The person moved the real window: its stack moves, with `moveStack`. */
  #followNativePlace() {
    if (!this.nativeStack || !this.place || this.placing || this.nativeFull) return;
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
    if (this.nativeFull) return;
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
      // SHL-2: the engine allows shell commands only in a native app that
      // runs them, and only while it says they are allowed.
      allowShell: this.native?.shellAllowed ? "true" : "false",
      // Its clipboard takes any kind of data (CPY-11).
      appClipboard: this.native?.clipboard ? "true" : "false",
      appearance: this.darkQuery.matches ? "dark" : "light",
      // A secret start for randomBytes and uuid (RND-1); the engine reads it once.
      randomSeed: [...crypto.getRandomValues(new Uint8Array(32))].map((b) => b.toString(16).padStart(2, "0")).join(""),
      // The browser's time zone, in seconds east of UTC (DAT-6).
      utcOffset: String(-new Date().getTimezoneOffset() * 60),
      ...systemDateForms(),
      fontNames: this.fonts.join("\n"),
      // The IDE's folders (IDE-2): files written there are kept between
      // visits. VFS-2: in a native app the page's store is a folder of its
      // own, /xtVFS, beside the real disk, and relative paths start there.
      "folder.preferences": this.#inStore(KEPT_FOLDERS.preferences),
      "folder.support": this.#inStore(KEPT_FOLDERS.support),
      "folder.xtvfs": this.native ? VFS_MOUNT : "/",
      // VFS-3: in a native app, the system's own folders too.
      ...Object.fromEntries(Object.entries(this.native?.folders ?? {}).map(([name, path]) => [`folder.${name.toLowerCase()}`, String(path)])),
      ...(this.native ? { currentFolder: VFS_MOUNT } : {}),
      ...this.native?.music,
      // ENV-1: `$PATH` and the others.
      ...Object.fromEntries(Object.entries(this.native?.environment ?? {}).map(([name, value]) => [`env.${name}`, String(value)])),
      ...this.#systemColors(),
    };
  }

  /** A path in the page's store as scripts see it (VFS-2). */
  #inStore(path) {
    return this.native ? VFS_MOUNT + path : path;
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
        if (!args.length && WITH_BUTTON.has(message)) args = ["1"];
        const sent = this.doubled(ref, message, args[0]);
        // A mouse message nothing on the message path handles isn't sent
        // (EVT-12): no job in the queue, and no redraw after it.
        if (QUIET_UNHEARD.has(sent) && quietly(() => this.host.heard(ref, sent)) === false) return Promise.resolve();
        const kind = EVENT_KINDS[sent];
        const tell = () => this.host.sendEvent(ref, sent, args);
        return kind ? this.#enqueueEvent(kind, tell) : this.enqueue(tell);
      },
      // Would anything hear the message (EVT-12)? True if it can't tell.
      heard: (ref, message) => quietly(() => this.host.heard(ref, message)) !== false,
      // What can complete the word being typed (IDE-9).
      complete: (ref, text, at, snippet) => quietly(() => this.host.complete(ref, text, at, snippet)),
      // What each piece of a script is (IDE-8); undefined if it can't tell.
      scriptWords: (script) => quietly(() => this.host.scriptWords(script)),
      // Edit mode (EDM-4): whether something was under the pointer.
      // Set properties of one part, then send it messages, as one job: one
      // redraw after them all, not one each (GRE-4).
      change: (ref, props, messages = []) =>
        this.enqueue(async () => {
          for (const [name, value] of props) this.host.setProperty(ref, name, value);
          for (const [message, args = []] of messages) await this.host.sendEvent(ref, message, args);
        }),
      edit: async (op, ref, data) => {
        let hit = null;
        await this.enqueue(async () => (hit = await this.host.edit(op, ref, data)));
        return hit;
      },
      // What a paint stroke so far paints (PNT-15): just asked, nothing runs.
      paintPreview: (ref, points) => quietly(() => this.host.paintPreview(ref, points)) ?? null,
      editPreview: (op, ref, data) => quietly(() => this.host.editPreview(op, ref, data)) ?? [],
      // A new control while it is drawn (TL-8): just asked, nothing runs.
      createPreview: (ref, data) => quietly(() => this.host.createPreview(ref, data)) ?? null,
      pathPreview: (ref, data) => quietly(() => this.host.pathPreview(ref, data)) ?? {},
      // What a player plays (PRT-11): a picked or written file as a blob.
      // VFS-2: in a native app, /xtVFS is the page's own store.
      mediaUrl: (name, paths) => linkedUrl(this.native, this.library, name, paths),
      focus: (ref) => this.enqueue(() => this.host.focusWindow(ref)),
      // Drawn places are in the window; the engine's are on the screen.
      move: (ref, rect) => this.enqueue(() => this.host.moveWindow(ref, this.#onScreen(rect))),
      close: (ref) => this.enqueue(() => this.host.closeWindow(ref)),
      resize: (ref, rect) => this.enqueue(() => this.host.resizeWindow(ref, this.#onScreen(rect))),
      minimize: (ref) => this.enqueue(() => this.host.minimizeWindow(ref)),
      escaped: () => this.#leaveFullscreen(),
      restore: (ref) => this.enqueue(() => this.host.restoreWindow(ref)),
      // A menu as the system's own (MNU-32), in the window it is for.
      systemPopup: (doc, x, y, ref, items, over) => {
        if (!this.native?.popups) return false;
        const sys = [...this.systemWindows.values()].find((s) => s.container.ownerDocument === doc);
        this.native.popupMenu(sys?.seq, x, y, ref, items, over);
        return true;
      },
      pick: (ref, item) => this.enqueue(() => this.host.chooseMenuItem(ref, item)),
      // Drag and drop (DRG-2).
      drag: (ref, op, data) => quietly(() => this.host.drag(op, ref, data)) ?? { accept: false, action: "copy" },
      // Where a point of one window is in the stack's window there (DRG-3):
      // with a system window for each stack, a drag goes from one to another.
      dropPlace: (doc, x, y) => {
        const all = [...this.systemWindows.values()];
        const from = all.find((s) => s.container.ownerDocument === doc);
        if (!from) return { doc, x, y };
        const [sx, sy] = [from.corner.left + x, from.corner.top + y];
        // The one in front there (DRG-9), not the one made first.
        const holds = ({ corner, win, closing }) => !win.closed && !closing && sx >= corner.left && sy >= corner.top && sx < corner.left + win.innerWidth && sy < corner.top + win.innerHeight;
        const to = all.filter(holds).sort((a, b) => (b.depth ?? 0) - (a.depth ?? 0))[0] ?? from;
        return { doc: to.container.ownerDocument, x: sx - to.corner.left, y: sy - to.corner.top };
      },
      // The windows what is dragged shows in, and how far each one's corner
      // is from the pressed one's (DRG-10).
      dragWindows: (doc) => {
        const all = [...this.systemWindows.values()].filter((s) => !s.win.closed && !s.closing);
        const from = all.find((s) => s.container.ownerDocument === doc);
        if (!from) return [{ doc, dx: 0, dy: 0 }];
        return all.map(({ container, corner }) => ({ doc: container.ownerDocument, dx: from.corner.left - corner.left, dy: from.corner.top - corner.top }));
      },
      // An app's window for what is dragged.
      dragImage: this.native?.dragImages ? (op, about) => this.native.dragImage(op, about) : undefined,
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
        this.pointerAt = [at.sx, at.sy];
        return quietly(() => this.host.setPointer(x, y, down, click, at));
      },
      // An image's SVG as pixels (DRW-4): just told to the engine.
      pixels: (ref, data) => quietly(() => this.host.setPixels(ref, data)),
      // A picture file no browser draws, as PNG bytes (IMG-22).
      picturePng: (bytes) => quietly(() => this.host.picturePng(bytes)),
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
      selection: (ref, start, end, seq) => quietly(() => this.host.setSelection(ref, start, end, seq)),
      // A key in a field: run its handlers, then say whether to type it
      // (EVT-1).
      key: (ref, message, args) =>
        this.#enqueueEvent(this.#keyKind(message), async () => {
          await this.host.sendEvent(ref, message, args);
          return this.host.eventPassed();
        }),
      // Draw the card again once what is waiting is done (PAR-5).
      redraw: () => this.enqueue(async () => {}),
      // With `show`, in the queue, which draws the change after it: a
      // click's hilite must show even when no script hears the click
      // (EVT-12 skips the send, and the redraw with it). Text typed into a
      // field is set at once, without a redraw.
      set: (ref, name, value, show = false) => {
        if (show) return this.enqueue(() => this.host.setProperty(ref, name, value));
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
  // TL-28: the modifier key held alone while a control may be drawn, and
  // whether a mouse button is down.
  #tapped = "";
  #pressing = false;
  #keysSent = "";
  #zoomNoted = false;

  /**
   * FNT-6: undo a browser's text-only zoom (Firefox's View > Zoom > Zoom
   * Text Only), so a stack's text fits the fields it was laid out for, and
   * say so once, with how to make everything bigger instead. A minimum font
   * size can't be undone; it is told too. Checked when the page starts,
   * and when its window comes back or changes size, as a browser says
   * nothing when text zoom changes.
   */
  #watchTextZoom(doc) {
    const win = doc?.defaultView;
    if (!win) return;
    const check = () => {
      let found;
      try {
        found = applyTextZoom(doc);
      } catch {
        return;
      }
      if (found.zoom === 1 && !found.minimum) return;
      if (this.#zoomNoted) return;
      this.#zoomNoted = true;
      try {
        if (win.localStorage.getItem("xtTextZoomNoted")) return;
        win.localStorage.setItem("xtTextZoomNoted", "1");
      } catch {
        // No storage: told once while the page is open.
      }
      const bigger = /Mac/.test(win.navigator?.platform ?? "") ? "Command-plus" : "Control-plus";
      const text =
        found.zoom !== 1
          ? `This browser is zooming text only. Stacks keep their text at its own size, so it fits their fields. To make everything bigger, zoom the whole page instead (View > Zoom In, or ${bigger}).`
          : "This browser has a minimum font size, so text smaller than it is drawn bigger and may not fit its field. It can be changed in the browser's font settings.";
      Promise.resolve(this.ui?.notice?.(text)).catch(() => {});
    };
    if (doc.readyState === "loading") doc.addEventListener("DOMContentLoaded", check, { once: true });
    else check();
    win.addEventListener("focus", check);
    win.addEventListener("resize", check);
  }

  /**
   * Command-period, or Control-period and Control-Break off macOS, stops the
   * running script (INT-2). In a dialog it stays the dialog's, and with
   * nothing running it is a key like any other.
   */
  #stopKey(e) {
    const mac = /Mac|iPhone|iPad/.test(navigator.platform ?? "");
    const stop = mac
      ? e.metaKey && !e.ctrlKey && e.key === "."
      : e.ctrlKey && !e.metaKey && (e.key === "." || e.key === "Cancel" || e.key === "Pause");
    if (!stop || e.altKey || e.repeat || !this.host || e.target.closest?.("dialog")) return false;
    try {
      if (!this.host.interrupt()) return false;
    } catch {
      return false;
    }
    e.preventDefault();
    e.stopImmediatePropagation();
    // A script in `wait ... with messages` isn't anyone's job now.
    this.enqueue(() => this.host.tick());
    return true;
  }

  /**
   * TL-28: while an object tool draws new controls, Command, Control, or
   * Option (Alt) goes back to the pointer tool. The arrow shows while the
   * key is down, and letting it go chooses the tool, so a shortcut such as
   * Command-Z, or a press with the key held, still does what it does and
   * the tool stays. `null` is the window losing the focus, as when
   * Command-Tab goes to another app.
   */
  #tapToPointer(e) {
    if (e?.type.startsWith("pointer")) this.#pressing = e.buttons !== 0;
    if (e?.type === "pointermove") return;
    const card = () => this.#documents().map((doc) => doc.querySelector(".xt-creating:not(.xt-painting)")).find(Boolean);
    const key = this.#tapped;
    if (e?.type === "keydown" && ["Meta", "Control", "Alt"].includes(e.key)) {
      if (e.repeat) return;
      // One key alone, not while a control is being dragged out.
      this.#tapped = !key && !this.#pressing && card() ? e.key : "";
      // Alt alone would open a browser's own menus on Windows and Linux.
      if (this.#tapped === "Alt") e.preventDefault();
    } else this.#tapped = "";
    for (const doc of this.#documents()) doc.documentElement.classList.toggle("xt-to-pointer", !!this.#tapped);
    if (e?.type !== "keyup" || !key || e.key !== key) return;
    const ref = card()?.dataset.ref;
    if (ref) this.events.edit("pointer", ref, {});
  }

  /**
   * Keep the engine told which keys are held (KEY-4). As in LiveCode, the
   * commandKey is Command on macOS and Control elsewhere. `null` (the
   * window lost focus) lets go of everything.
   */
  #trackKeys(e) {
    if (e?.type === "keydown" && this.#stopKey(e)) return;
    this.#tapToPointer(e);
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

  /**
   * The control with the keyboard focus, just told to the engine for the
   * focusedObject (EVT-20); empty when the focus leaves the stacks.
   */
  #tellFocus(doc) {
    const tell = (el) => {
      if (!this.host) return;
      const ref = el?.closest?.("[data-ref]")?.dataset.ref ?? "";
      try {
        this.host.setFocus(ref);
      } catch {
        // The engine isn't ready yet.
      }
    };
    // KEY-15: which control got the focus from a press. A redraw focuses it
    // again, as a new element with the same reference; Tab gives it anew.
    let pressing = false;
    doc.addEventListener("pointerdown", () => (pressing = true), true);
    for (const name of ["pointerup", "pointercancel"]) doc.addEventListener(name, () => setTimeout(() => (pressing = false)), true);
    doc.addEventListener("keydown", (e) => {
      pressing = false;
      if (e.key === "Tab") this.clickedRef = null;
    }, true);
    doc.addEventListener("focusin", (e) => {
      const ref = e.target.closest?.("[data-ref]")?.dataset.ref ?? null;
      if (pressing || ref !== this.clickedRef) this.clickedRef = pressing ? ref : null;
      tell(e.target);
    });
    doc.addEventListener("focusout", (e) => {
      if (!e.relatedTarget) tell(null);
    });
  }

  /**
   * KEY-14: a character typed with Command, Control, or Option held, that
   * no menu item or button took: to the field being typed in, else the
   * front card, if something hears it. A field's own copy, cut, paste,
   * select all, and undo go on, as a page can't do them later: for them
   * the message is only a notice.
   */
  #modifierKey(e) {
    if (e.defaultPrevented || !this.host) return;
    if (this.ignoreKeysFrom && e.target === this.ignoreKeysFrom) return;
    const own = modifierMessage(e);
    if (!own) return;
    const typing = e.target.closest?.("textarea, input, select, dialog, [contenteditable]");
    const field = typing?.closest(".xt-card") ? typing.closest("[data-ref]") : null;
    if (typing && !field) return;
    const ref = field?.dataset.ref ?? keyTarget(e, this.clickedRef)?.ref ?? this.#frontCardRef();
    const [message, key] = own;
    if (!ref || !this.events.heard(ref, message)) return;
    const editing = field && message === "commandKeyDown" && "acvxz".includes(key.toLowerCase());
    if (!editing) e.preventDefault();
    const typed = this.events.key(ref, message, [key]);
    // An Option character is typed once no handler has refused it.
    if (field && message === "optionKeyDown") {
      typed.then((passed) => passed && typing.isConnected && !typing.readOnly && typeInto(typing, key));
    }
  }

  #keyOutsideFields(e) {
    if (!this.host || e.metaKey || e.ctrlKey || e.isComposing) return;
    if (this.#noticeKey(e, "down")) return;
    if (e.target.closest?.("textarea, input, select, dialog, [contenteditable]")) return;
    // MNU-42: a named key a menu item has is the item's, not the card's.
    const named = shortcutKey(e);
    if (isNamedKey(named) && !this.native?.menus) {
      try {
        if (findShortcut(this.host.view(), named, false, e)) return;
      } catch {
        // The engine isn't ready yet.
      }
    }
    // KEY-15: a control with the keyboard gets the key, not the front card.
    const focused = keyTarget(e, this.clickedRef);
    if (focused?.own) return;
    const own = keyMessage(e, false);
    // Option-typed characters stay out of keyDown, as before.
    this.#keyToFrontCard(e, own && !(e.altKey && own[0] === "keyDown") ? own : null, focused?.ref);
  }

  /**
   * KEY-15: a slider or a locked field with the keyboard hears its keys too.
   * The browser moves or scrolls it at once, so for it they are only a
   * notice, as the arrows are in a field (KEY-6). Whether it was one's.
   */
  #noticeKey(e, way) {
    if (!e.target.matches?.('input[type=range], textarea[readonly], .xt-styled[contenteditable="false"]')) return false;
    const ref = keyTarget(e, this.clickedRef)?.ref;
    if (!ref) return false;
    const code = keyCode(e);
    const own = keyMessage(e, false);
    const down = [...(code > 0 ? [["rawKeyDown", [String(code)]]] : []), ...(own ? [own] : [])];
    for (const [message, args] of way === "up" ? keyUpMessages(e) : down) {
      if (this.events.heard(ref, message)) this.#enqueueEvent(this.#keyKind(message), () => this.host.sendEvent(ref, message, args));
    }
    return true;
  }

  /**
   * A key's messages to the front card, or to `card`: rawKeyDown with its key code
   * first, if something hears it (KEY-6); then, unless a handler took
   * rawKeyDown, the key's own message. Messages added for FN-4 are sent
   * only to a card whose message path handles them (EVT-12), so a key
   * with nothing listening keeps doing what the browser does.
   */
  #keyToFrontCard(e, own, card = this.#frontCardRef()) {
    if (!card) return;
    const heard = (m) => {
      try {
        return this.host.heard(card, m) !== false;
      } catch {
        return true;
      }
    };
    const code = keyCode(e);
    const raw = code > 0 && heard("rawKeyDown");
    if (own && QUIET_KEYS.has(own[0]) && !heard(own[0])) own = null;
    const leaves = e.key === "Escape" && this.#fullscreenStack();
    if (!raw && !own && !leaves) return;
    e.preventDefault();
    this.#enqueueEvent(this.#keyKind("keyDown"), async () => {
      if (raw) {
        await this.host.sendEvent(card, "rawKeyDown", [String(code)]);
        if (!this.host.eventPassed()) return;
      }
      if (own) await this.host.sendEvent(card, own[0], own[1]);
      if (leaves && (!own || this.host.eventPassed())) await this.host.leaveFullscreen(leaves);
    });
  }

  /** The frontmost fullscreen stack (WIN-50), palettes before it or not, or
   *  null: also while a modal stack waits for an answer. */
  #fullscreenStack() {
    try {
      const open = describeWindows(this.host.view()).filter((w) => !w.iconic);
      if (open.some((w) => w.mode === "modal" && !w.fullscreen)) return null;
      return open.findLast((w) => w.fullscreen)?.ref ?? null;
    } catch {
      return null;
    }
  }

  /** WIN-52: Escape, which no script handled, leaves fullscreen. */
  #leaveFullscreen() {
    const ref = this.#fullscreenStack();
    if (ref) this.enqueue(() => this.host.leaveFullscreen(ref));
  }

  /**
   * WIN-51: a fullscreen stack in the empty mode is as large as the screen
   * (left, top, right, bottom), also after it changes size, less its menubar.
   * `place` turns a place in the page into one on the screen.
   */
  #fitFullscreen(windows, [left, top, right, bottom], place = (at) => this.#onScreen(at)) {
    const full = windows.filter((w) => w.fullscreen === "resize" && !w.iconic);
    if (!full.length) this.fullscreenSent = null;
    for (const w of full) {
      const rect = shift(fullscreenRect(w, { width: right - left, height: bottom - top }), left, top);
      const c = w.content;
      if (right <= left || rect === `${c.left},${c.top},${c.left + c.width},${c.top + c.height}`) continue;
      // Asked once for each size: a stack that didn't get it isn't asked
      // again at every drawing.
      if (this.fullscreenSent === `${w.ref} ${rect}`) continue;
      this.fullscreenSent = `${w.ref} ${rect}`;
      this.enqueue(() => this.host.resizeWindow(w.ref, place(rect)));
    }
  }

  /** Letting go of a key: rawKeyUp, then keyUp for a character (KEY-7). */
  #keyUpOutsideFields(e) {
    if (!this.host || e.metaKey || e.ctrlKey || e.isComposing) return;
    if (this.#noticeKey(e, "up")) return;
    if (e.target.closest?.("textarea, input, select, dialog, [contenteditable]")) return;
    const card = keyTarget(e, this.clickedRef)?.ref ?? this.#frontCardRef();
    if (!card) return;
    for (const [message, args] of keyUpMessages(e)) {
      let heard = true;
      try {
        heard = this.host.heard(card, message) !== false;
      } catch {
        // The engine can't tell: send it.
      }
      if (heard) this.#enqueueEvent("keyUp", () => this.host.sendEvent(card, message, args));
    }
  }

  /** What flushEvents calls a key's message: a key held down repeats. */
  #keyKind(message) {
    if (/keyup$/i.test(message)) return "keyUp";
    return this.#documents().some((doc) => doc.defaultView?.event?.repeat) ? "autoKey" : "keyDown";
  }

  /** The current card of the front window, or null. */
  #frontCardRef() {
    try {
      // `top` comes as true (the view's JSON turns "true" into a boolean).
      const front = Object.values(this.host.view().windows ?? {}).find((w) => w.top === true || w.top === "true");
      return front?.card?.ref ?? null;
    } catch {
      return null;
    }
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
    // BTN-12: a button's own key clicks it, in the window the key is in,
    // before any menu's shortcut.
    if (this.host && !e.repeat && !(this.ignoreKeysFrom && e.target === this.ignoreKeysFrom)) {
      const doc = e.target?.ownerDocument ?? document;
      const typing = e.target.closest?.("textarea, input, [contenteditable]");
      const card = e.target.closest?.(".xt-card") ?? doc.querySelector(".xt-top .xt-card");
      // Alt and a letter types nothing, but on a Mac (BTN-24), and F1 and
      // its like never do.
      const types = typing && !(e.metaKey || e.ctrlKey || (e.altKey && !isMacPlatform()) || /^F\d+$/.test(e.key));
      const button = card && !types ? findAccelButton(card, e) : null;
      if (button) {
        e.preventDefault();
        button.click();
        return;
      }
    }
    // The system's own menus have their shortcuts (STA-6).
    if (!this.host || this.native?.menus) return;
    if (this.ignoreKeysFrom && e.target === this.ignoreKeysFrom) return;
    const typing = Boolean(e.target.closest?.("textarea, input, select, dialog, [contenteditable]"));
    // MNU-42: without Command or Control, only a named key is a shortcut,
    // and while text is typed only an F key: Tab, Return, the arrows, and
    // the rest stay the field's.
    const named = shortcutKey(e);
    if (!(e.metaKey || e.ctrlKey)) {
      if (!isNamedKey(named) || (typing && !/^f\d+$/.test(named))) return;
    }
    // Control and Alt together type a character on some keyboards (AltGr).
    if (typing && e.altKey && !isNamedKey(named)) return;
    // MNU-41: with Option or Shift held, the key's own letter, not what
    // they make of it (Option-Z types an Omega on a Mac).
    const letter = /^(?:Key|Digit)(.)$/.exec(e.code ?? "")?.[1];
    const key = isNamedKey(named) ? named : (e.altKey || e.shiftKey) && letter ? letter : e.key;
    let found = null;
    try {
      found = findShortcut(this.host.view(), key, typing, e);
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
 * How far down a window must go to have its top, with a title bar of
 * `title` pixels above its box, inside the working screen it is on
 * (WIN-41): the one that holds its center, else the nearest. 0 if it is.
 */
export function roomAbove({ left, top, width, height }, title, workingRects) {
  const [x, y] = [left + width / 2, top + height / 2];
  let best = null;
  for (const line of String(workingRects).split("\n")) {
    const [l, t, r, b] = line.split(",").map(Number);
    // No screen: nothing to keep to.
    if (!(r > l && b > t)) continue;
    const away = Math.max(l - x, 0, x - r) ** 2 + Math.max(t - y, 0, y - b) ** 2;
    if (!best || away < best.away) best = { away, t };
  }
  return best ? Math.max(0, best.t - (top - title)) : 0;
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

/**
 * The web view's own context menu (Reload, Back, Inspect Element) has no
 * place over a stack (STA-24, maintainer 2026-12-12): Reload doesn't bring
 * a stack's window back, and in one window it starts the whole page over.
 * A right click or Control-click there is the stack's, for menus scripts
 * will show. A browser part's page keeps its own menu.
 */
function noWebMenu(e) {
  e.preventDefault();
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

/** The view with only the windows `keep` says, for drawing them apart. */
export function onlyWindows(view, keep) {
  if (!view?.windows) return view;
  const windows = Object.fromEntries(Object.entries(view.windows).filter(([, w]) => keep(w)));
  return { ...view, windows };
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

/** Can a person type here: a field, the cell of a table, a dialog's box. */
function isTextField(el) {
  if (!el) return false;
  if (el.isContentEditable || el.tagName === "TEXTAREA") return true;
  return el.tagName === "INPUT" && !["button", "checkbox", "radio", "range", "color", "file"].includes(el.type);
}
