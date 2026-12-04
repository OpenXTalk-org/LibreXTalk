// history.mjs: the Script area's memory, like a terminal prompt's. Scripts
// that were run come back with the up and down arrows, also on the next visit.

const KEY = "xt-script-history";
const MOST = 50;

export class ScriptHistory {
  /** `storage` is the browser's localStorage, or null where it is off. */
  constructor(storage) {
    this.storage = storage;
    this.scripts = [];
    try {
      const saved = JSON.parse(storage?.getItem(KEY) ?? "[]");
      if (Array.isArray(saved)) this.scripts = saved.filter((s) => typeof s === "string");
    } catch {
      // Not readable: start with none.
    }
    this.#rest();
  }

  /** Back to the newest end, where nothing is being looked through. */
  #rest() {
    this.at = this.scripts.length;
    this.draft = "";
  }

  /** A script was run. The same one again isn't kept twice in a row. */
  add(script) {
    if (script.trim() && script !== this.scripts.at(-1)) {
      this.scripts.push(script);
      this.scripts.splice(0, this.scripts.length - MOST);
      try {
        this.storage?.setItem(KEY, JSON.stringify(this.scripts));
      } catch {
        // Storage is full: it is remembered until the page closes.
      }
    }
    this.#rest();
  }

  /** The script before, or null. What was typed is kept for the way back. */
  older(current) {
    let at = this.at - 1;
    // What was just run is still in the editor: go to the one before it.
    if (this.at === this.scripts.length && this.scripts[at] === current) at--;
    if (at < 0) return null;
    if (this.at === this.scripts.length) this.draft = current;
    this.at = at;
    return this.scripts[at];
  }

  /** The script after, or what was being typed, or null at the end. */
  newer() {
    if (this.at >= this.scripts.length) return null;
    this.at++;
    return this.scripts[this.at] ?? this.draft;
  }
}

/** Up and down in `area` go through `history` when the cursor can't move. */
export function recallWithArrows(area, history) {
  area.addEventListener("keydown", (e) => {
    const up = e.key === "ArrowUp";
    if ((!up && e.key !== "ArrowDown") || e.shiftKey || e.altKey || e.metaKey || e.ctrlKey || e.isComposing) return;
    const before = area.selectionStart;
    if (before !== area.selectionEnd) return;
    // After the browser has moved the cursor, if there was a line to go to.
    setTimeout(() => {
      if (area.selectionStart !== before) return;
      const script = up ? history.older(area.value) : history.newer();
      if (script === null) return;
      area.value = script;
      const place = up ? 0 : script.length;
      area.setSelectionRange(place, place);
    });
  });
}
