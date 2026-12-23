// guide.mjs: the user guide (docs/guide/, GDE-1) as one page, guide.html,
// which Help > User Guide shows (GDE-2), as the dictionary's page is made.
//
//   node tools/guide.mjs [out.html]     (default target/web/guide.html)
//
// The contents come from the guide's README; each chapter is a section.
// A link to another chapter goes to its section, and a link into the
// dictionary goes to dictionary.html beside this page.

import { mkdirSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const dir = join(root, "docs/guide");

/** The chapters, in their files' order: `{ file, title, body }`. */
export function readChapters(from = dir) {
  return readdirSync(from)
    .filter((f) => /^\d\d-.*\.md$/.test(f))
    .sort()
    .map((file) => {
      const body = readFileSync(join(from, file), "utf8");
      const title = (body.match(/^# (.*)$/m) ?? [, file])[1];
      return { file, title, body };
    });
}

const esc = (s) => s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");
const chapterId = (file) => file.replace(/\.md$/, "");
/** A dictionary entry's anchor on its page, as tools/dictionary.mjs makes it. */
const entryId = (file) => file.replace(/\.md$/, "").replaceAll(".", "-");

/** Where a link in the guide goes on the page. */
function href(target) {
  const dict = target.match(/^\.\.\/dictionary\/([^#]+\.md)$/);
  if (dict) return dict[1] === "README.md" ? "dictionary.html" : `dictionary.html#${entryId(dict[1])}`;
  const chapter = target.match(/^(\d\d-[^#/]+)\.md(#.*)?$/);
  if (chapter) return `#${chapter[1]}`;
  return target;
}

/** Inline Markdown: `code`, **bold**, and links. */
function inline(text) {
  let out = "";
  const re = /`([^`]+)`|\*\*([^*]+)\*\*|\[([^\]]+)\]\(([^)]+)\)/g;
  let last = 0;
  for (let m; (m = re.exec(text)); last = re.lastIndex) {
    out += esc(text.slice(last, m.index));
    if (m[1] !== undefined) out += `<code>${esc(m[1])}</code>`;
    else if (m[2] !== undefined) out += `<b>${inline(m[2])}</b>`;
    else out += `<a href="${esc(href(m[4]))}">${inline(m[3])}</a>`;
  }
  return out + esc(text.slice(last));
}

/** A chapter's Markdown to HTML: headings, paragraphs, lists, and code. */
function body(md) {
  const html = [];
  let para = [];
  let list = null;
  const flush = () => {
    if (para.length) html.push(`<p>${inline(para.join(" "))}</p>`);
    para = [];
    if (list) html.push(`<${list.tag}>${list.items.map((i) => `<li>${inline(i)}</li>`).join("")}</${list.tag}>`);
    list = null;
  };
  const lines = md.split("\n");
  for (let i = 0; i < lines.length; i++) {
    const line = lines[i];
    const item = line.match(/^(-|\d+\.) (.*)$/);
    if (line.startsWith("```")) {
      flush();
      const kind = line.slice(3).trim() || "text";
      const code = [];
      for (i++; i < lines.length && !lines[i].startsWith("```"); i++) code.push(lines[i]);
      const label = kind === "output" ? `<span class="label">Shows</span>` : "";
      html.push(`<pre class="code ${esc(kind)}">${label}${esc(code.join("\n"))}</pre>`);
    } else if (line.startsWith("# ")) {
      flush();
    } else if (line.startsWith("## ")) {
      flush();
      html.push(`<h3>${inline(line.slice(3))}</h3>`);
    } else if (item) {
      if (para.length) flush();
      const tag = item[1] === "-" ? "ul" : "ol";
      if (list && list.tag !== tag) flush();
      list ??= { tag, items: [] };
      list.items.push(item[2]);
    } else if (line.trim() === "") {
      flush();
    } else {
      para.push(line.trim());
    }
  }
  flush();
  return html.join("\n");
}

/** The whole page: the README's words, the contents, and every chapter. */
export function buildPage(chapters = readChapters(), intro = readFileSync(join(dir, "README.md"), "utf8")) {
  // The README's first paragraphs, before its list of chapters.
  const lead = intro.split(/^## /m)[0];
  const contents = chapters.map((c) => `<li><a href="#${chapterId(c.file)}">${esc(c.title)}</a></li>`).join("");
  const sections = chapters
    .map((c) => `<section id="${chapterId(c.file)}"><h2>${esc(c.title)}</h2>\n${body(c.body)}</section>`)
    .join("\n");
  return `<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>libreXTalk User Guide</title>
<style>
  :root { --bg: #ffffff; --fg: #1d1d1f; --muted: #6b6b70; --line: #e3e3e8; --code: #f5f5f7; --accent: #2b5fd9; }
  @media (prefers-color-scheme: dark) {
    :root { --bg: #18181a; --fg: #ececf0; --muted: #a0a0a8; --line: #333338; --code: #222226; --accent: #8fb0ff; }
  }
  body { margin: 0; background: var(--bg); color: var(--fg); font: 15px/1.55 system-ui, sans-serif; }
  main { padding: 12px 24px 80px; max-width: 760px; margin: 0 auto; }
  h1 { font-size: 24px; margin: 16px 0 8px; }
  section { border-top: 1px solid var(--line); margin-top: 28px; scroll-margin-top: 12px; }
  h2 { font-size: 20px; margin: 20px 0 6px; }
  h3 { font-size: 16px; margin: 18px 0 4px; }
  code, pre { font-family: ui-monospace, Menlo, monospace; font-size: 13px; }
  code { background: var(--code); padding: 0 4px; border-radius: 4px; }
  pre.code { background: var(--code); padding: 10px 12px; border-radius: 6px; overflow-x: auto; white-space: pre; }
  pre.output { border-left: 3px solid var(--accent); }
  pre .label { display: block; font: 11px system-ui, sans-serif; color: var(--muted); margin-bottom: 2px; }
  a { color: var(--accent); }
  nav ol { padding-left: 22px; }
</style>
</head>
<body>
<main>
<h1>libreXTalk User Guide</h1>
${body(lead)}
<nav><h3>Contents</h3><ol>${contents}</ol></nav>
${sections}
</main>
</body>
</html>
`;
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const out = process.argv[2] ?? join(root, "target/web/guide.html");
  const chapters = readChapters();
  mkdirSync(dirname(out), { recursive: true });
  writeFileSync(out, buildPage(chapters));
  console.log(`Wrote ${out} (${chapters.length} chapters)`);
}
