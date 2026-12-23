// dictionary.mjs: build the syntax dictionary page from docs/dictionary.
//
//   node tools/dictionary.mjs [out.html]     (default target/web/dictionary.html)
//
// One self-contained HTML page: every entry, grouped by type, with a search
// box, links between entries, and light and dark colors. No dependencies;
// the entries' Markdown is the small subset they use (headings, paragraphs,
// lists, fenced code, inline code, and links to other entries).

import { mkdirSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const dir = join(root, "docs/dictionary");

const TYPE_ORDER = [
  ["command", "Commands"],
  ["function", "Functions"],
  ["property", "Properties"],
  ["message", "Messages"],
  ["control", "Control structures and handlers"],
  ["keyword", "Keywords"],
  ["operator", "Operators"],
  ["constant", "Constants"],
  ["chunk", "Chunks"],
  ["object", "Objects"],
];

/** Read every entry: its header fields, body, and file name. */
export function readEntries(from = dir) {
  return readdirSync(from)
    .filter((f) => f.endsWith(".md") && f !== "README.md")
    .sort()
    .map((file) => {
      // Windows checkouts may turn line endings into CRLF.
      const text = readFileSync(join(from, file), "utf8").replaceAll("\r\n", "\n");
      const m = /^---\n([\s\S]*?)\n---\n([\s\S]*)$/.exec(text);
      if (!m) throw new Error(`${file}: no header`);
      const fields = {};
      for (const line of m[1].split("\n")) {
        const at = line.indexOf(":");
        fields[line.slice(0, at).trim()] = line.slice(at + 1).trim();
      }
      return { file, fields, body: m[2] };
    });
}

const esc = (s) => s.replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll(">", "&gt;").replaceAll('"', "&quot;");
const anchor = (file) => file.replace(/\.md$/, "").replaceAll(".", "-");

/** Inline Markdown: `code` and [text](entry.md) links. */
function inline(text) {
  let out = "";
  const re = /`([^`]+)`|\[([^\]]+)\]\(([^)]+)\)/g;
  let last = 0;
  for (let m; (m = re.exec(text)); last = re.lastIndex) {
    out += esc(text.slice(last, m.index));
    if (m[1] !== undefined) out += `<code>${esc(m[1])}</code>`;
    else {
      // A link into the user guide goes to its page beside this one (GDE-2).
      const guide = m[3].match(/^\.\.\/guide\/(\d\d-[^#]+)\.md$/);
      out += `<a href="${guide ? `guide.html#${guide[1]}` : `#${anchor(m[3])}`}">${inline(m[2])}</a>`;
    }
  }
  return out + esc(text.slice(last));
}

/** A body's Markdown to HTML (the first heading is left out: the page
 *  shows the name itself). */
function body(md) {
  const html = [];
  const lines = md.split("\n");
  let para = [];
  const flush = () => {
    if (para.length) html.push(`<p>${inline(para.join(" "))}</p>`);
    para = [];
  };
  for (let i = 0; i < lines.length; i++) {
    const line = lines[i];
    if (line.startsWith("```")) {
      flush();
      const info = line.slice(3).trim();
      const code = [];
      for (i++; i < lines.length && !lines[i].startsWith("```"); i++) code.push(lines[i]);
      const kind = info.split(" ")[0] || "text";
      const label = kind === "output" ? "Shows" : "";
      html.push(`<pre class="code ${kind}">${label ? `<span class="label">${label}</span>` : ""}${esc(code.join("\n"))}</pre>`);
    } else if (line.startsWith("# ")) {
      flush();
    } else if (line.startsWith("## ")) {
      flush();
      html.push(`<h4>${inline(line.slice(3))}</h4>`);
    } else if (line.trim() === "") {
      flush();
    } else {
      para.push(line.trim());
    }
  }
  flush();
  return html.join("\n");
}

/**
 * The page's sections: the language's words by type, then the IDE's own
 * handlers (DIC-4), the entries whose header says `category: ide`, in a
 * section of their own, for people writing the IDE and its add-ons.
 */
function groups(entries) {
  const ide = (e) => e.fields.category === "ide";
  return [
    ...TYPE_ORDER.map(([type, title]) => ({ type, title, list: entries.filter((e) => e.fields.type === type && !ide(e)) })),
    { type: "ide", title: "IDE", list: entries.filter(ide) },
  ];
}

/** The whole page. */
export function buildPage(entries) {
  const sections = groups(entries).map(({ type, title, list }) => {
    if (!list.length) return "";
    const items = list
      .map((e) => {
        const f = e.fields;
        const words = [f.name, f.synonyms, f.type].join(" ").toLowerCase();
        const meta = [
          `<span class="tag">${esc(f.type)}</span>`,
          ...f.layer.split(",").map((l) => `<span class="tag layer">${esc(l.trim())}</span>`),
          f.status !== "built" ? `<span class="tag status">${esc(f.status)}</span>` : "",
        ].join(" ");
        const extra = [
          f.synonyms ? `<div class="row"><b>Synonyms</b> ${inline(f.synonyms.split(",").map((s) => `\`${s.trim()}\``).join(", "))}</div>` : "",
          f.rules ? `<div class="row"><b>Rules</b> ${esc(f.rules)}</div>` : "",
          f.compat ? `<div class="row"><b>Also in</b> ${esc(f.compat)}</div>` : "",
          f.platforms && f.platforms !== "all" ? `<div class="row"><b>Platforms</b> ${esc(f.platforms)}</div>` : "",
        ].join("");
        return `<article id="${anchor(e.file)}" data-words="${esc(words)}">
<h3>${esc(f.name)}</h3><div class="meta">${meta}</div>${extra}
${body(e.body)}
</article>`;
      })
      .join("\n");
    const nav = list.map((e) => `<a href="#${anchor(e.file)}" data-words="${esc([e.fields.name, e.fields.synonyms].join(" ").toLowerCase())}">${esc(e.fields.name)}</a>`).join("");
    return { type, title, items, nav, count: list.length };
  }).filter(Boolean);

  return `<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>libreXTalk Dictionary</title>
<style>
  :root { --bg: #ffffff; --fg: #1d1d1f; --muted: #6b6b70; --line: #e3e3e8; --code: #f5f5f7; --accent: #2b5fd9; --tag: #eef1f7; }
  @media (prefers-color-scheme: dark) {
    :root { --bg: #18181a; --fg: #ececf0; --muted: #a0a0a8; --line: #333338; --code: #222226; --accent: #8fb0ff; --tag: #26282e; }
  }
  * { box-sizing: border-box; }
  body { margin: 0; background: var(--bg); color: var(--fg); font: 15px/1.5 system-ui, sans-serif; }
  header { position: sticky; top: 0; z-index: 2; background: var(--bg); border-bottom: 1px solid var(--line); padding: 12px 16px; display: flex; gap: 16px; align-items: center; flex-wrap: wrap; }
  header h1 { font-size: 18px; margin: 0; }
  header .count { color: var(--muted); font-size: 13px; }
  #search { flex: 1; min-width: 180px; max-width: 420px; padding: 6px 10px; border: 1px solid var(--line); border-radius: 6px; background: var(--code); color: var(--fg); font: inherit; }
  .layout { display: grid; grid-template-columns: 240px 1fr; }
  nav { position: sticky; top: 57px; height: calc(100vh - 57px); overflow: auto; border-right: 1px solid var(--line); padding: 8px 12px 40px; font-size: 13px; }
  nav h2 { font-size: 12px; text-transform: uppercase; letter-spacing: .04em; color: var(--muted); margin: 14px 0 4px; }
  nav a { display: block; padding: 1px 0; color: var(--fg); text-decoration: none; }
  nav a:hover { color: var(--accent); }
  main { padding: 8px 24px 80px; max-width: 900px; min-width: 0; }
  main > section > h2 { margin: 28px 0 8px; padding-bottom: 4px; border-bottom: 1px solid var(--line); }
  article { padding: 14px 0; border-bottom: 1px solid var(--line); scroll-margin-top: 64px; }
  article h3 { margin: 0; font-family: ui-monospace, Menlo, monospace; font-size: 18px; }
  article h4 { margin: 12px 0 4px; font-size: 13px; text-transform: uppercase; letter-spacing: .04em; color: var(--muted); }
  .meta { margin: 4px 0 6px; }
  .tag { display: inline-block; font-size: 11px; padding: 1px 7px; border-radius: 10px; background: var(--tag); color: var(--muted); }
  .tag.status { color: #b45309; }
  .row { font-size: 13px; color: var(--muted); }
  .row b { color: var(--fg); font-weight: 600; margin-right: 4px; }
  code, pre { font-family: ui-monospace, Menlo, monospace; font-size: 13px; }
  code { background: var(--code); padding: 0 4px; border-radius: 4px; }
  pre.code { background: var(--code); padding: 10px 12px; border-radius: 6px; overflow-x: auto; margin: 6px 0; white-space: pre; }
  pre.output { border-left: 3px solid var(--accent); }
  pre .label { display: block; font: 11px system-ui, sans-serif; color: var(--muted); margin-bottom: 2px; }
  a { color: var(--accent); }
  .hidden { display: none !important; }
  @media (max-width: 720px) { .layout { grid-template-columns: 1fr; } nav { display: none; } main { padding: 8px 16px 60px; } }
</style>
</head>
<body>
<header>
  <h1>libreXTalk Dictionary</h1>
  <span class="count">${entries.length} entries</span>
  <input id="search" type="search" placeholder="Search names and synonyms" aria-label="Search the dictionary">
</header>
<div class="layout">
<nav aria-label="Entries">
${sections.map((s) => `<h2>${esc(s.title)}</h2>${s.nav}`).join("\n")}
</nav>
<main>
${sections.map((s) => `<section data-type="${s.type}"><h2>${esc(s.title)} <span class="count">(${s.count})</span></h2>\n${s.items}</section>`).join("\n")}
</main>
</div>
<script>
  const search = document.getElementById("search");
  const show = (fits) => {
    for (const el of document.querySelectorAll("[data-words]")) el.classList.toggle("hidden", !fits(el));
    for (const s of document.querySelectorAll("main section")) {
      s.classList.toggle("hidden", !s.querySelector("article:not(.hidden)"));
    }
  };
  const find = () => {
    const q = search.value.trim().toLowerCase();
    show((el) => q === "" || el.dataset.words.includes(q));
  };
  search.addEventListener("input", find);
  // A word looked up from a script (IDE-16): the entries with
  // that whole word in a name or synonym, or else with it in part of one.
  const lookUp = (word) => {
    const q = word.toLowerCase();
    const named = (el) => el.dataset.words.split(/[\\s,]+/).includes(q);
    search.value = word;
    if ([...document.querySelectorAll("article[data-words]")].some(named)) show(named);
    else find();
    scrollTo(0, 0);
  };
  const fromAddress = () => {
    const word = /^#word=(\\w+)$/.exec(location.hash)?.[1];
    if (word) lookUp(word);
  };
  addEventListener("hashchange", fromAddress);
  fromAddress();
</script>
</body>
</html>
`;
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const out = process.argv[2] ?? join(root, "target/web/dictionary.html");
  const entries = readEntries();
  mkdirSync(dirname(out), { recursive: true });
  writeFileSync(out, buildPage(entries));
  console.log(`Wrote ${out} (${entries.length} entries)`);
}
