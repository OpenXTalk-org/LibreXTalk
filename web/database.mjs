// database.mjs: SQLite databases in a web page (DB-6), the page's side of
// the database library (crates/xt-database). SQLite is a WebAssembly module
// of its own (crates/xt-database-web), which the page loads only when a
// script opens a database: from xt-database.js beside the page, or from the
// page itself in a standalone whose stack uses databases.
//
// SQLite works on files in the module's memory. This puts a file in when it
// is opened, and writes it back to the page's files after changes, where it
// lasts as long as the page's other files do (IDE-2).

import { parentOf } from "./library.mjs";

/** How long after a change a database is written back, so that a loop of
 *  many changes writes it once. */
const KEEP_AFTER_MS = 250;

/** Whether a stack's text opens databases, so a standalone needs SQLite. */
export function usesDatabases(text) {
  return /\bopenDatabase\b|\brevOpenDatabase\b/i.test(text);
}

let databaseText = null;

/** The module as text: gzipped, in base64 (tools/database.mjs). */
export function databaseModuleText(page = globalThis) {
  if (typeof XT_DATABASE_TEXT === "string" && XT_DATABASE_TEXT) return Promise.resolve(XT_DATABASE_TEXT);
  // A script element, as a page opened from disk may not fetch files.
  databaseText ??= new Promise((done, fail) => {
    const script = page.document.createElement("script");
    script.src = "xt-database.js";
    script.onload = () => done(page.xtDatabaseText);
    script.onerror = () => {
      databaseText = null; // It may be there on the next try.
      script.remove();
      fail(new Error("the page's database module, xt-database.js, could not be loaded"));
    };
    page.document.head.append(script);
  });
  return databaseText;
}

/** The module's bytes from that text. */
export async function databaseModuleBytes(text) {
  const packed = Uint8Array.from(atob(text), (c) => c.charCodeAt(0));
  const stream = new Blob([packed]).stream().pipeThrough(new DecompressionStream("gzip"));
  return new Uint8Array(await new Response(stream).arrayBuffer());
}

export class PageDatabases {
  #x;
  #files;
  #log;
  /** The files SQLite has: name to the bytes last read or written. */
  #kept = new Map();
  #timer = null;

  /**
   * @param {Uint8Array} bytes the module
   * @param {object} files the page's files (StackLibrary)
   * @param {(problem: string) => void} log told when a file can't be kept
   */
  static async start(bytes, files, log) {
    const page = {
      now: () => Date.now(),
      zone: (at) => -60 * new Date(at * 1000).getTimezoneOffset(),
      random: () => crypto.getRandomValues(new Uint32Array(1))[0],
    };
    const { instance } = await WebAssembly.instantiate(bytes, { page });
    return new PageDatabases(instance.exports, files, log);
  }

  constructor(exports, files, log) {
    this.#x = exports;
    this.#files = files;
    this.#log = log;
  }

  /** The answer to a call when no database was ever opened (DB-1). */
  static none(name) {
    return name === "openDatabases" ? "t" : `e${btoa("revdberr,invalid connection id")}`;
  }

  /** A mistake as `openDatabase` gives it: text, not an error. */
  static problem(why) {
    return databaseWire(`revdberr,${why}`);
  }

  /** Answer a call: its name and arguments, and the answer, as FGN-4. */
  call(name, line) {
    const args = line ? line.split(",") : [];
    const opening = name === "openDatabase";
    if (opening) args[1] = databaseWire(this.#put(databaseTextOf(args[1])));
    // `attach "other.db"`: put in too, or SQLite may not open it.
    const sql = { executeSQL: 1, queryDatabase: 1, dataFromQuery: 3 }[name];
    if (sql !== undefined) {
      const found = databaseTextOf(args[sql]).matchAll(/\b(?:attach(?:\s+database)?|into)\s+(["'])(.+?)\1/gi);
      for (const [, , file] of found) this.#put(file, true);
    }
    const answer = this.#ask("xtdb_call", name, new TextEncoder().encode(args.join(",")));
    if (opening || name === "closeDatabase" || name === "commitDatabase") {
      const problem = this.keep();
      if (name === "closeDatabase" && this.#x.xtdb_let_go() === 0) this.#kept.clear();
      if (problem && !opening) return PageDatabases.problem(problem);
    } else if (sql !== undefined) {
      this.#timer ??= setTimeout(() => this.keep(), KEEP_AFTER_MS);
    }
    return answer;
  }

  /**
   * Write changed databases back to the page's files now; none while a
   * transaction is open. Gives why one couldn't be kept, or "".
   */
  keep() {
    clearTimeout(this.#timer);
    this.#timer = null;
    let problem = "";
    const names = new TextDecoder().decode(this.#bytes("xtdb_names"));
    for (const name of names.split("\n").filter(Boolean)) {
      // Only files this page put in: others are SQLite's own.
      if (!this.#kept.has(name)) continue;
      const now = this.#bytes("xtdb_file", name);
      const before = this.#kept.get(name);
      if (before && before.length === now.length && before.every((b, i) => b === now[i])) continue;
      this.#kept.set(name, now);
      try {
        this.#files.writeFile(name, now, false);
      } catch (e) {
        problem = e?.message ?? String(e);
        this.#log(problem);
      }
    }
    return problem;
  }

  /**
   * Put the file a script names in SQLite's memory, unless it is there.
   * Gives the name SQLite knows it by. One in no folder there is isn't put
   * in, and so can't be opened.
   */
  #put(path, exactly = false) {
    const uri = /^file:([^?]*)/.exec(path);
    const given = uri ? uri[1] : path;
    if (!given || given === ":memory:" || /[?&]mode=memory\b/.test(path)) return path;
    // `/my.db` and `my.db` are one file, which must not be in twice.
    const name = this.#files.fileKey(given);
    if (exactly && name !== given) return path;
    if (!this.#kept.has(name)) {
      let bytes = null;
      if (this.#files.exists(name)) bytes = this.#files.readFile(name);
      else if (!this.#files.exists(parentOf(name), true) || this.#files.exists(name, true)) return path;
      this.#ask("xtdb_put", name, bytes ?? new Uint8Array(0));
      this.#kept.set(name, bytes);
    }
    return uri ? `file:${name}${path.slice(uri[0].length)}` : name;
  }

  /** Call the module with a name and bytes; its answer as text. */
  #ask(call, name = "", bytes = new Uint8Array(0)) {
    return new TextDecoder().decode(this.#bytes(call, name, bytes));
  }

  #bytes(call, name = "", bytes = new Uint8Array(0)) {
    const known = new TextEncoder().encode(name);
    const at = this.#x.xtdb_input(known.length + bytes.length);
    // The memory may move with each call, so it is asked for each time.
    const memory = new Uint8Array(this.#x.memory.buffer);
    memory.set(known, at);
    memory.set(bytes, at + known.length);
    const failed = this.#x[call](known.length);
    const out = new Uint8Array(this.#x.memory.buffer, this.#x.xtdb_output_ptr(), this.#x.xtdb_output_len()).slice();
    if (failed) throw new Error(new TextDecoder().decode(out));
    return out;
  }
}

/** Text as the engine reads it (FGN-4): `t` and its UTF-8 in base64. */
function databaseWire(text) {
  let binary = "";
  for (const byte of new TextEncoder().encode(text)) binary += String.fromCharCode(byte);
  return `t${btoa(binary)}`;
}

export function databaseTextOf(one) {
  return one ? new TextDecoder().decode(Uint8Array.from(atob(one.slice(1)), (c) => c.charCodeAt(0))) : "";
}
