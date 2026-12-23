#!/usr/bin/env node
// Audit of what libreXTalk implements, rebuilt from its own files.
//
//   node tools/audit.mjs            print the report to standard output
//   node tools/audit.mjs --write    write docs/audits/implementation-audit.md
//
// No dependencies. It cross-checks these sources and prints where they
// disagree:
//   1. the dictionary (docs/dictionary/*.md front matter),
//   2. the code (Rust, the standard library's .xt files, the web page),
//   3. the tests (which rule ids they mention),
//   4. docs/syntax-origins.md (words checked against other dialects),
//   5. what the engine itself says it knows (LST-1: the commandNames,
//      the functionNames, the propertyNames), asked of a built `xt`
//      (target/release/xt or target/debug/xt, or $XT); without one, that
//      section says "not checked".
// What it cannot see is listed at the end of the report ("Not checked").

import { existsSync, mkdtempSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { tmpdir } from "node:os";
import { join, relative, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const SKIP = new Set([".git", "target", "node_modules", ".claude", "OXTStackSamples", "OXTSamples2"]);

function walk(dir, out = []) {
  for (const name of readdirSync(dir)) {
    if (SKIP.has(name)) continue;
    const path = join(dir, name);
    const st = statSync(path);
    if (st.isDirectory()) walk(path, out);
    else out.push(path);
  }
  return out;
}

const files = walk(root).map((p) => relative(root, p));
const isTest = (f) => /(^|\/)tests?(\/|\.rs$|\.mjs$)|\.test\.mjs$|(^|\/)test\.mjs$/.test(f);
const isCode = (f) => /\.(rs|xt|mjs|html)$/.test(f) && !f.startsWith("docs/") && !f.startsWith("tools/");
const read = (f) => readFileSync(join(root, f), "utf8");

// ---- rule ids -----------------------------------------------------------

const RANGE = /\b([A-Z][A-Z0-9]{1,5})-(\d+)\s+(?:to|through)\s+(?:\1-)?(\d+)\b/g;
const SINGLE = /\b([A-Z][A-Z0-9]{1,5})-(\d+)\b/g;

function ruleIds(text) {
  const ids = new Set();
  for (const m of text.matchAll(RANGE)) {
    const [from, to] = [Number(m[2]), Number(m[3])];
    if (to >= from && to - from < 200) for (let n = from; n <= to; n++) ids.add(`${m[1]}-${n}`);
  }
  for (const m of text.matchAll(SINGLE)) ids.add(`${m[1]}-${m[2]}`);
  return ids;
}

const testIds = new Set();
const codeIds = new Set();
const codeWords = new Set();
for (const f of files) {
  if (!/\.(rs|xt|mjs|html)$/.test(f) || f.startsWith("docs/")) continue;
  const text = read(f);
  if (isTest(f)) for (const id of ruleIds(text)) testIds.add(id);
  // A Rust file's own `#[cfg(test)]` module is a test too (xt-outline's
  // tests live beside its code).
  else if (f.endsWith(".rs") && text.includes("#[cfg(test)]")) for (const id of ruleIds(text.slice(text.indexOf("#[cfg(test)]")))) testIds.add(id);
  else if (isCode(f)) {
    for (const id of ruleIds(text)) codeIds.add(id);
    for (const w of text.matchAll(/[A-Za-z][A-Za-z0-9]*/g)) codeWords.add(w[0].toLowerCase());
  }
}

// ---- the dictionary -----------------------------------------------------

function frontMatter(text) {
  const m = text.match(/^---\n([\s\S]*?)\n---/);
  const out = {};
  if (!m) return out;
  for (const line of m[1].split("\n")) {
    const i = line.indexOf(":");
    if (i > 0) out[line.slice(0, i).trim()] = line.slice(i + 1).trim();
  }
  return out;
}

// `compat:` lists dialects, sometimes with a note in parentheses, a version
// number, or a semicolon. Reduce each to the dialect's name.
function compatNames(text) {
  if (!text) return [];
  const names = [];
  let depth = 0;
  let piece = "";
  for (const ch of text) {
    if (ch === "(") depth++;
    if (ch === ")") depth--;
    if ((ch === "," || ch === ";") && depth === 0) { names.push(piece); piece = ""; } else piece += ch;
  }
  names.push(piece);
  const alias = { OXT: "OpenXTalk", "OpenXTalk Beyond": "OpenXTalk" };
  return [...new Set(names
    .map((n) => n.replace(/\(.*$/s, "").replace(/\s+\d+(\.\d+)*\s*$/, "").trim())
    .filter(Boolean)
    .map((n) => alias[n] ?? n))];
}

const dictFiles = files.filter((f) => f.startsWith("docs/dictionary/") && f.endsWith(".md") && !f.endsWith("/README.md"));
const entries = dictFiles.map((f) => {
  const fm = frontMatter(read(f));
  const split = (s) => (s ? s.split(",").map((x) => x.trim()).filter(Boolean) : []);
  return {
    file: f,
    name: fm.name ?? f.split("/").pop().split(".")[0],
    type: fm.type ?? "?",
    status: fm.status ?? "?",
    synonyms: split(fm.synonyms),
    rules: [...ruleIds(fm.rules ?? "")],
    compat: compatNames(fm.compat),
  };
});

const tally = (list, key) => {
  const t = new Map();
  for (const e of list) t.set(key(e), (t.get(key(e)) ?? 0) + 1);
  return [...t].sort((a, b) => b[1] - a[1]);
};

const byTypeStatus = new Map();
for (const e of entries) {
  const row = byTypeStatus.get(e.type) ?? {};
  row[e.status] = (row[e.status] ?? 0) + 1;
  byTypeStatus.set(e.type, row);
}
const statuses = [...new Set(entries.map((e) => e.status))].sort();

const builtNoTest = entries.filter((e) => e.status === "built" && e.rules.length && !e.rules.some((r) => testIds.has(r)));
const builtNoRules = entries.filter((e) => e.status === "built" && !e.rules.length);
const notInCode = entries.filter((e) => {
  if (!/[A-Za-z]/.test(e.name)) return false; // operators such as + and <=
  const names = [e.name, ...e.synonyms].map((n) => n.split(/\s+/)[0].toLowerCase());
  return !names.some((n) => codeWords.has(n));
});
const compatOf = (name) => entries.filter((e) => e.compat.includes(name));

// ---- syntax-origins.md --------------------------------------------------

const origins = [];
for (const line of read("docs/syntax-origins.md").split("\n")) {
  if (!line.startsWith("|") || /^\|\s*-/.test(line) || /^\|\s*Word\s*\|/.test(line)) continue;
  const cells = line.split(/(?<!\\)\|/).slice(1, -1).map((c) => c.trim().replace(/\\\|/g, "|"));
  if (cells.length < 5) continue;
  const words = [...cells[0].matchAll(/`([^`]+)`/g)].map((m) => m[1]);
  origins.push({ words, origin: cells[1], status: cells[3].toLowerCase(), rule: cells[4] });
}
const statusLabel = (t) => (/^not planned/.test(t) ? "not planned" : /^to check/.test(t) ? "to check" : (t.match(/^(built|planned|stored|partial)/) ?? ["other"])[0]);
const originStatus = tally(origins, (o) => statusLabel(o.status));
const dictNames = new Set(entries.flatMap((e) => [e.name, ...e.synonyms].map((n) => n.toLowerCase())));
// Only single words are checked: a form such as `read from process` is a phrase, not a name.
const noEntry = (w) => /^[A-Za-z][A-Za-z0-9]*$/.test(w) && !dictNames.has(w.toLowerCase());
const builtWithoutEntry = origins.filter((o) => statusLabel(o.status) === "built" && o.words.some(noEntry));
const notBuilt = origins.filter((o) => statusLabel(o.status) !== "built");

// ---- unbuilt OXT properties ---------------------------------------------

const unbuilt = read("crates/xt-core/src/unbuilt-properties.txt")
  .split("\n").filter((l) => l.trim() && !l.startsWith("#"));

// ---- part kinds ----------------------------------------------------------

const partsText = read("crates/xt-core/src/stdlib/parts.xt").split("\n");
const kinds = [];
let cur = null;
for (const line of partsText) {
  const head = line.match(/^part (\w+)(.*)$/);
  if (head) {
    cur = { name: head[1], extends: (head[2].match(/extends (\w+)/) ?? [])[1] ?? "", kind: (head[2].match(/kind "([^"]+)"/) ?? [])[1] ?? "", props: 0, messages: 0 };
    kinds.push(cur);
  } else if (/^end part/.test(line)) cur = null;
  else if (cur && /^\s+property /.test(line)) cur.props++;
  else if (cur && /^\s+messages /.test(line)) cur.messages += line.split(",").length;
}

// ---- what the engine says it knows (LST-1) --------------------------------

function engineLists() {
  const xt = [process.env.XT, join(root, "target/release/xt"), join(root, "target/debug/xt")].find((f) => f && existsSync(f));
  if (!xt) return null;
  const dir = mkdtempSync(join(tmpdir(), "xt-audit-"));
  const script = join(dir, "names.xt");
  writeFileSync(script, ["put \"##commands\"", "put the commandNames", "put \"##functions\"", "put the functionNames", "put \"##properties\"", "put the propertyNames", "put \"##end\""].join("\n") + "\n");
  const run = spawnSync(xt, ["run", script], { encoding: "utf8", input: "" });
  rmSync(dir, { recursive: true, force: true });
  if (run.status !== 0) return null;
  const lists = {};
  let at = null;
  for (const line of run.stdout.split("\n")) {
    const head = line.match(/^##(\w+)$/);
    if (head) at = head[1] === "end" ? null : (lists[head[1]] = []);
    else if (at && line.trim()) at.push(line.trim().toLowerCase());
  }
  return { xt: relative(root, xt), ...lists };
}
const engine = engineLists();

// The standard library's own commands and functions (handlers in
// stdlib/*.xt) and the properties its part kinds declare: the engine's
// lists name only what Rust knows.
const stdlibHandlers = new Set();
const stdlibProps = new Set();
for (const f of files.filter((f) => f.startsWith("crates/xt-core/src/stdlib/") && f.endsWith(".xt"))) {
  for (const line of read(f).split("\n")) {
    const h = line.match(/^(?:on|command|function)\s+(\w+)/);
    if (h) stdlibHandlers.add(h[1].toLowerCase());
    const pr = line.match(/^\s+property\s+(\w+)/);
    if (pr) stdlibProps.add(pr[1].toLowerCase());
  }
}
const ofType = (t) => entries.filter((e) => e.type === t);
const namesOf = (e) => [e.name, ...e.synonyms].map((n) => n.toLowerCase());
function engineGap(type, known, extra) {
  if (!known) return null;
  const dict = new Set(ofType(type).flatMap(namesOf));
  const all = new Set(entries.flatMap(namesOf));
  const knownSet = new Set([...known, ...extra]);
  return {
    // The engine accepts it, but no entry of any kind names it, nor begins
    // with it (`lock` is documented as `lock screen`). Names starting with
    // `xt` are the standard library's private helpers, which need none.
    noEntry: known.filter((w) => !all.has(w) && !w.startsWith("xt") && ![...all].some((n) => n.startsWith(w + " "))),
    privateNames: known.filter((w) => w.startsWith("xt") && !all.has(w)),
    // An entry of this kind says built, but neither the engine nor the
    // standard library knows any of its names.
    unknown: ofType(type).filter((e) => e.status === "built" && !namesOf(e).some((n) => knownSet.has(n) || n.includes(" "))),
    count: known.length,
    dict: dict.size,
  };
}
const gaps = engine && {
  command: engineGap("command", engine.commands, stdlibHandlers),
  function: engineGap("function", engine.functions, stdlibHandlers),
  property: engineGap("property", engine.properties, stdlibProps),
};

// ---- the report ---------------------------------------------------------

const out = [];
const p = (s = "") => out.push(s);
const list = (items, f = (x) => x) => (items.length ? items.forEach((x) => p(`- ${f(x)}`)) : p("None."));
const table = (head, rows) => {
  p(`| ${head.join(" | ")} |`);
  p(`|${head.map(() => "---").join("|")}|`);
  rows.forEach((r) => p(`| ${r.join(" | ")} |`));
  p();
};
const sum = (o) => Object.values(o).reduce((x, y) => x + y, 0);

p("# Implementation audit");
p();
p("Generated by `node tools/audit.mjs --write` from the repository's own files. Do not edit by hand; fix the source and run it again.");
p();
p(`Files read: ${files.length}; dictionary entries: ${entries.length}; rule ids found in tests: ${testIds.size}, in code: ${codeIds.size}.`);
p();
p("## 1. The dictionary by kind and status");
p();
table(["Kind", ...statuses, "Total"], [...byTypeStatus].sort((a, b) => sum(b[1]) - sum(a[1])).map(([t, r]) => [t, ...statuses.map((s) => r[s] ?? 0), sum(r)]));
p("Entries by dialect they say they match (`compat:`; one entry can be in several):");
p();
table(["Dialect", "Entries", "Built", "Partial", "Planned"], tally(entries.flatMap((e) => e.compat.map((c) => ({ c }))), (x) => x.c).map(([c, n]) => {
  const es = compatOf(c);
  return [c, n, es.filter((e) => e.status === "built").length, es.filter((e) => e.status === "partial").length, es.filter((e) => e.status === "planned").length];
}));
p(`Entries with no \`compat:\` line: ${entries.filter((e) => !e.compat.length).length}.`);
p();
p("## 2. What the dictionary says is not complete");
p();
p("**Partial** (each entry says what is missing):");
p();
list(entries.filter((e) => e.status === "partial"), (e) => `\`${e.name}\` (${e.type}) — \`${e.file}\``);
p();
p("**Planned or other status:**");
p();
list(entries.filter((e) => !["built", "partial"].includes(e.status)), (e) => `\`${e.name}\` (${e.type}): ${e.status}`);
p();
p("## 3. Do the claims have evidence?");
p();
p(`- Entries marked \`built\` whose rule ids appear in **no test**: ${builtNoTest.length}.`);
p(`- Entries marked \`built\` with **no rule ids** at all: ${builtNoRules.length}.`);
p(`- Entries whose name and synonyms appear **nowhere in the code** (Rust, \`.xt\`, web page): ${notInCode.length}.`);
p();
p("A rule id found in a test comment or a test script counts as evidence; it does not prove the behavior is tested well. Ranges such as `SUB-1 to SUB-3` are expanded.");
p();
p("### 3a. Built, but no test mentions any of its rule ids");
p();
list(builtNoTest, (e) => `\`${e.name}\` (${e.type}): ${e.rules.join(", ")}`);
p();
p("### 3b. Built, with no rule ids");
p();
list(builtNoRules, (e) => `\`${e.name}\` (${e.type})`);
p();
p("### 3c. Not found in the code");
p();
list(notInCode, (e) => `\`${e.name}\` (${e.type}, ${e.status})`);
p();
p("## 4. Words checked against other dialects (`docs/syntax-origins.md`)");
p();
p(`Rows: ${origins.length}, naming ${origins.reduce((n, o) => n + o.words.length, 0)} words.`);
p();
table(["Status in the table", "Rows"], originStatus.map(([s, n]) => [s, n]));
p("### 4a. Not built (or not fully)");
p();
list(notBuilt, (o) => `${o.words.map((w) => `\`${w}\``).join(", ")} — ${o.origin}; ${o.status}${o.rule && o.rule !== "—" ? ` (${o.rule})` : ""}`);
p();
p("### 4b. Said to be built, but a single word has no dictionary entry or synonym");
p();
list(builtWithoutEntry, (o) => `${o.words.filter(noEntry).map((w) => `\`${w}\``).join(", ")} (${o.rule})`);
p();
p("### 4c. Said to be not built, but the dictionary or the code has the word");
p();
p("Each is either a stale row in `docs/syntax-origins.md` or a word that exists only in part (a property stored but not acted on, for example). Check each.");
p();
const staleRows = notBuilt.map((o) => ({ o, found: o.words.filter((w) => /^[A-Za-z][A-Za-z0-9]*$/.test(w) && (dictNames.has(w.toLowerCase()) || codeWords.has(w.toLowerCase()))) })).filter((x) => x.found.length);
list(staleRows, ({ o, found }) => `${found.map((w) => `\`${w}\` (${dictNames.has(w.toLowerCase()) ? "dictionary" : "code only"})`).join(", ")} — the table says: ${o.status}`);
p();
p("## 5. OpenXTalk properties not built");
p();
p(`${unbuilt.length} standard properties are listed in \`crates/xt-core/src/unbuilt-properties.txt\` (from OXT-Beyond's \`the propertyNames\`, observed 2026-12-16). Setting one warns (WRN-2) and keeps it as a custom property.`);
p();
p("## 6. Object kinds (from `crates/xt-core/src/stdlib/parts.xt`)");
p();
const base = kinds.find((k) => k.name === "part");
p(`Every kind starts with the generic \`part\`'s ${base?.props ?? "?"} properties (PRT-17), and its own declaration wins. The table counts each kind's **own** declarations.`);
p();
table(["Kind", "Extends", "Widget kind string", "Own properties", "Message lines"], kinds.map((k) => [`\`${k.name}\``, k.extends ? `\`${k.extends}\`` : "", k.kind ? `\`${k.kind}\`` : "", k.props, k.messages]));
p("## 7. What the engine says it knows (LST-1)");
p();
if (!gaps) {
  p("Not checked: no built `xt` was found (build it with `cargo build -p xt-cli`, or set `$XT`).");
  p();
} else {
  p(`Asked of \`${engine.xt}\` with \`the commandNames\`, \`the functionNames\`, and \`the propertyNames\`. The standard library's handlers (${stdlibHandlers.size}) and the properties its part kinds declare (${stdlibProps.size}) count as known too.`);
  p();
  table(["Kind", "The engine lists", "Dictionary names (with synonyms)", "Listed, no entry", "Built entries nothing knows"], ["command", "function", "property"].map((k) => [k, gaps[k].count, gaps[k].dict, gaps[k].noEntry.length, gaps[k].unknown.length]));
  for (const k of ["command", "function", "property"]) {
    p(`### 7${"abc"["command function property".split(" ").indexOf(k)]}. ${{ command: "Commands", function: "Functions", property: "Properties" }[k]}`);
    p();
    p("Listed by the engine, with no dictionary entry or synonym:");
    p();
    list(gaps[k].noEntry, (w) => `\`${w}\``);
    p();
    if (gaps[k].privateNames.length) {
      p(`Private helpers (\`xt\` names, which need no entry): ${gaps[k].privateNames.map((w) => `\`${w}\``).join(", ")}.`);
      p();
    }
    p("Entries marked built whose names neither the engine's list nor the standard library has (a phrase such as `play stop` is skipped). Most are built and tested: the engine's LST-1 lists are incomplete, which is a bug of its own (`docs/audits/field-notes.md`); a few are forms parsed as part of another command (`copy`, `cut`, `remove`):");
    p();
    list(gaps[k].unknown, (e) => `\`${e.name}\` — \`${e.file}\``);
    p();
  }
}
p("## 8. Not checked");
p();
list([
  "The messages the engine sends: it has no list of them to ask (only the dictionary's `message` entries and the tests).",
  "Coverage against HyperTalk's and OpenXTalk's own full vocabularies: `docs/syntax-origins.md` is the only list of other dialects' words used here, so a word nobody entered there is invisible. Compare with OXT-Beyond's dictionary where it is available.",
  "Whether a test with the right rule id really tests the behavior, and whether a `built` entry is built correctly.",
  "The features in `docs/claude/05-implementation-status.md` (arrays, timers, file formats and so on): they are prose, not data. Check them by hand.",
  "Properties per object kind compared with OpenXTalk's and HyperCard's lists: only counts are given.",
]);

const text = out.join("\n") + "\n";
if (process.argv.includes("--write")) {
  writeFileSync(join(root, "docs/audits/implementation-audit.md"), text);
  console.error(`wrote docs/audits/implementation-audit.md (${out.length} lines)`);
} else process.stdout.write(text);
