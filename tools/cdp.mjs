// cdp.mjs: drive headless Chrome from Node.js through the Chrome DevTools
// Protocol, for browser tests that really click (CLAUDE.md 5.18). It uses
// only Node's built-in WebSocket client (Node 22+), so the project gains
// no dependencies.
//
//   const browser = await Browser.launch();
//   const page = await browser.open("file:///.../page.html");
//   await page.click(".xt-button");
//   await browser.close();

import { spawn } from "node:child_process";
import { existsSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

/** Where Chrome usually is; CHROME overrides. Returns null if none. */
export function findChrome() {
  const candidates = [
    process.env.CHROME,
    "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
    "/Applications/Chromium.app/Contents/MacOS/Chromium",
    "/usr/bin/google-chrome",
    "/usr/bin/google-chrome-stable",
    "/usr/bin/chromium",
    "/usr/bin/chromium-browser",
    "C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe",
  ];
  return candidates.find((p) => p && existsSync(p)) ?? null;
}

/**
 * What `promise` gives, or an error after `ms`: a Chrome that has stopped
 * answering would otherwise be waited for without end (2026-12-26).
 */
function within(ms, promise, what) {
  let timer;
  const late = new Promise((_, reject) => {
    timer = setTimeout(() => reject(new Error(`Chrome didn't answer in ${ms / 1000} seconds: ${what}`)), ms);
  });
  return Promise.race([promise, late]).finally(() => clearTimeout(timer));
}

export class Browser {
  /**
   * Start headless Chrome. A busy CI machine sometimes takes Chrome a long
   * time to start, or it hangs, so each try waits up to 45 seconds and a
   * Chrome that didn't come up is stopped and started again, three tries
   * in all.
   */
  static async launch(options = {}) {
    let last;
    for (let attempt = 1; attempt <= 3; attempt++) {
      try {
        return await Browser.#launchOnce(options);
      } catch (e) {
        last = e;
      }
    }
    throw last;
  }

  static async #launchOnce({ chrome = findChrome(), colorScheme = "light" } = {}) {
    if (!chrome) throw new Error("No Chrome found (set CHROME to its path)");
    const profile = mkdtempSync(join(tmpdir(), "xt-chrome-"));
    const proc = spawn(
      chrome,
      [
        "--headless=new",
        "--disable-gpu",
        "--no-first-run",
        "--no-default-browser-check",
        // Stay off the network: no looking for devices to cast to (macOS
        // asks the person about that), no downloads in the background, and
        // no host is ever found. The tests' pages are files.
        "--disable-features=MediaRouter,DialMediaRouteProvider,OptimizationHints,Translate",
        "--disable-background-networking",
        "--disable-component-update",
        "--disable-sync",
        "--host-resolver-rules=MAP * ~NOTFOUND",
        // Sounds play without a click first, and silently (SND-2 tests).
        "--autoplay-policy=no-user-gesture-required",
        "--mute-audio",
        // REC-6: a microphone that only beeps, never the real one, and
        // nobody to ask for it.
        "--use-fake-device-for-media-stream",
        "--use-fake-ui-for-media-stream",
        // A page standing in for the native app opens a window per stack
        // without a click first (STA-11 tests).
        "--disable-popup-blocking",
        // Play to no sound device: GitHub's machines have none, and playback
        // sometimes never started there.
        "--disable-audio-output",
        "--no-sandbox",
        `--user-data-dir=${profile}`,
        "--remote-debugging-port=0",
        "--window-size=1100,800",
        `--blink-settings=preferredColorScheme=${colorScheme === "dark" ? 0 : 1}`,
        "about:blank",
      ],
      { stdio: ["ignore", "ignore", "pipe"] },
    );
    // Chrome prints "DevTools listening on ws://..." when it is ready.
    const url = await new Promise((resolve, reject) => {
      let err = "";
      const timer = setTimeout(() => {
        proc.kill();
        rmSync(profile, { recursive: true, force: true });
        reject(new Error(`Chrome did not start: ${err}`));
      }, 45000);
      proc.stderr.on("data", (chunk) => {
        err += chunk;
        const m = /DevTools listening on (ws:\/\/\S+)/.exec(err);
        if (m) {
          clearTimeout(timer);
          resolve(m[1]);
        }
      });
      proc.on("exit", (code) => reject(new Error(`Chrome exited (${code}): ${err}`)));
    });
    const browser = new Browser(proc, profile, new WebSocket(url));
    try {
      const opened = new Promise((resolve, reject) => {
        browser.ws.addEventListener("open", resolve, { once: true });
        browser.ws.addEventListener("error", reject, { once: true });
      });
      await within(20000, opened, "connecting");
      // Up, but does it answer? If not, `launch` tries another.
      await within(20000, browser.send("Browser.getVersion"), "its version");
    } catch (e) {
      proc.kill("SIGKILL");
      rmSync(profile, { recursive: true, force: true });
      throw e;
    }
    return browser;
  }

  constructor(proc, profile, ws) {
    this.proc = proc;
    this.profile = profile;
    this.ws = ws;
    this.nextId = 1;
    this.pending = new Map();
    this.listeners = [];
    ws.addEventListener("message", (e) => {
      const msg = JSON.parse(e.data);
      if (msg.id && this.pending.has(msg.id)) {
        const { resolve, reject } = this.pending.get(msg.id);
        this.pending.delete(msg.id);
        if (msg.error) reject(new Error(msg.error.message));
        else resolve(msg.result);
      } else if (msg.method) {
        for (const l of this.listeners) l(msg);
      }
    });
  }

  send(method, params = {}, sessionId) {
    const id = this.nextId++;
    this.ws.send(JSON.stringify({ id, method, params, sessionId }));
    const answer = new Promise((resolve, reject) => this.pending.set(id, { resolve, reject }));
    return within(60000, answer, method);
  }

  /** Open a new tab at `url` and wait for it to load. */
  async open(url) {
    const { targetId } = await this.send("Target.createTarget", { url: "about:blank" });
    const { sessionId } = await this.send("Target.attachToTarget", { targetId, flatten: true });
    const page = new Page(this, sessionId);
    await page.send("Page.enable");
    await page.send("Runtime.enable");
    const loaded = new Promise((resolve) => {
      const l = (msg) => {
        if (msg.sessionId === sessionId && msg.method === "Page.loadEventFired") {
          this.listeners = this.listeners.filter((x) => x !== l);
          resolve();
        }
      };
      this.listeners.push(l);
    });
    await page.send("Page.navigate", { url });
    await within(60000, loaded, `loading ${url}`);
    return page;
  }

  /** Close every page opened since the browser started, and any they
   *  opened themselves. The blank one it started with stays. */
  async closePages() {
    const { targetInfos } = await this.send("Target.getTargets");
    const pages = targetInfos.filter((t) => t.type === "page" && t.url !== "about:blank");
    await Promise.all(pages.map(({ targetId }) => this.send("Target.closeTarget", { targetId }).catch(() => {})));
  }

  async close() {
    try {
      await this.send("Browser.close");
    } catch {
      // Already closing.
    }
    this.ws.close();
    // Ended by a signal it has no exit code: waiting for the exit then, which
    // has come already, hung a run whose tests had all passed.
    await new Promise((r) => (this.proc.exitCode !== null || this.proc.signalCode !== null ? r() : this.proc.on("exit", r)));
    // Chrome's crash handler and its updater have this pipe too, and can
    // outlive it: while it is open, Node waits for them and never ends.
    this.proc.stderr.destroy();
    rmSync(this.profile, { recursive: true, force: true });
  }
}

class Page {
  constructor(browser, sessionId) {
    this.browser = browser;
    this.sessionId = sessionId;
  }

  send(method, params) {
    return this.browser.send(method, params, this.sessionId);
  }

  /** Evaluate JavaScript in the page and return its value. */
  async eval(expression) {
    const r = await this.send("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true });
    if (r.exceptionDetails) throw new Error(r.exceptionDetails.exception?.description ?? r.exceptionDetails.text);
    return r.result.value;
  }

  /** Wait until `expression` is truthy in the page; returns its value. */
  async waitFor(expression, { timeout = 5000, what = expression } = {}) {
    const end = Date.now() + timeout;
    for (;;) {
      const v = await this.eval(expression);
      if (v) return v;
      if (Date.now() > end) throw new Error(`Timed out waiting for: ${what}`);
      await new Promise((r) => setTimeout(r, 25));
    }
  }

  /**
   * The center of the first element matching `selector`: of its first
   * line box, so a link wrapped onto two lines is pressed on its words, not
   * between the lines (a block element has one box, its whole).
   */
  async center(selector) {
    const box = await this.waitFor(
      `(() => { const el = document.querySelector(${JSON.stringify(selector)});
        if (!el) return null; const r = [...el.getClientRects()].find((b) => b.width && b.height) ?? el.getBoundingClientRect();
        return r.width && r.height ? { x: r.left + r.width / 2, y: r.top + r.height / 2 } : null; })()`,
      { what: `a visible ${selector}` },
    );
    return box;
  }

  /** The center of the first `selector` element whose text is `text` (a
   *  menu item's label, without its shortcut, MNU-41). */
  async centerWithText({ selector, text }) {
    return this.waitFor(
      `(() => { const el = [...document.querySelectorAll(${JSON.stringify(selector)})]
          .find((e) => (e.querySelector(".xt-menu-label") ?? e).textContent.trim() === ${JSON.stringify(text)});
        if (!el) return null; const r = [...el.getClientRects()].find((b) => b.width && b.height) ?? el.getBoundingClientRect();
        return r.width && r.height ? { x: r.left + r.width / 2, y: r.top + r.height / 2 } : null; })()`,
      { what: `${selector} with text "${text}"` },
    );
  }

  async mouse(type, x, y, extra = {}) {
    await this.send("Input.dispatchMouseEvent", { type, x, y, button: "left", buttons: type === "mouseReleased" ? 0 : 1, clickCount: 1, ...extra });
  }

  /** A real click: the mouse moves, presses, and releases. `selector`
   *  may be a CSS selector, or `{ selector, text }` for the first match
   *  whose text is `text`. `modifiers` holds keys down, as CDP counts
   *  them: 1 Alt (Option), 2 Control, 4 Command, 8 Shift. */
  async click(selector, { clickCount = 1, modifiers = 0 } = {}) {
    const { x, y } = typeof selector === "string" ? await this.center(selector) : await this.centerWithText(selector);
    await this.send("Input.dispatchMouseEvent", { type: "mouseMoved", x, y, modifiers });
    await this.mouse("mousePressed", x, y, { clickCount, modifiers });
    await this.mouse("mouseReleased", x, y, { clickCount, modifiers });
  }

  /** Press on `selector`, move by (dx, dy) in steps, and release. */
  async drag(selector, dx, dy) {
    const { x, y } = await this.center(selector);
    await this.send("Input.dispatchMouseEvent", { type: "mouseMoved", x, y });
    await this.mouse("mousePressed", x, y);
    for (let i = 1; i <= 5; i++) {
      await this.send("Input.dispatchMouseEvent", { type: "mouseMoved", x: x + (dx * i) / 5, y: y + (dy * i) / 5, button: "left", buttons: 1 });
    }
    await this.mouse("mouseReleased", x + dx, y + dy);
  }

  /** Type text into whatever has the keyboard focus. */
  async type(text) {
    await this.send("Input.insertText", { text });
  }

  /** Press a character's key, as a person does: the page gets keydown, and
   *  types it or not (`type` only puts text in). */
  async press(text) {
    for (const c of text) {
      const up = c.toUpperCase();
      const code = { " ": "Space", "\n": "Enter" }[c] ?? (/[A-Z]/.test(up) ? `Key${up}` : /[0-9]/.test(c) ? `Digit${c}` : "");
      const k = { key: c === "\n" ? "Enter" : c, code, windowsVirtualKeyCode: c === "\n" ? 13 : up.charCodeAt(0) };
      await this.send("Input.dispatchKeyEvent", { type: "keyDown", text: c === "\n" ? "\r" : c, ...k });
      await this.send("Input.dispatchKeyEvent", { type: "keyUp", ...k });
    }
  }

  /** Press and release a key, with `{ shift, alt, ctrl, meta }` held. */
  async key(key, held = {}) {
    // The DevTools Protocol's bits: Alt 1, Control 2, Meta 4, Shift 8.
    const modifiers = (held.alt ? 1 : 0) | (held.ctrl ? 2 : 0) | (held.meta ? 4 : 0) | (held.shift ? 8 : 0);
    await this.send("Input.dispatchKeyEvent", { type: "keyDown", key, code: key, modifiers });
    await this.send("Input.dispatchKeyEvent", { type: "keyUp", key, code: key, modifiers });
  }
}
