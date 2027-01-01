// hypercard-icons.mjs: make web/pictures/hypercard.tsv (HCI-1) from a folder
// of SVG files named "<number> - <name>.svg".
//
//   node tools/hypercard-icons.mjs --update      the newest from their own
//                                                repository, xTalk-Classic-Icons
//   node tools/hypercard-icons.mjs "<folder>"    a folder on this computer
//
// The pack is kept here, so that building needs no network.
//
// These are the maintainer's own icons for the numbers HyperCard's built-in
// icons had, for stacks that ask for them. The files come from drawing
// programs, so what isn't the drawing is left out: comments, titles, the
// program's own names, and above all pictures inside a file, which can be
// the ones it was drawn from.
import { existsSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { execFileSync } from "node:child_process";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const REPOSITORY = "https://github.com/OpenXTalk-org/xTalk-Classic-Icons";

const LICENSE = `# Icons for the numbers of HyperCard's built-in icons (HCI-1).
# One a line: hypercard, number, name, and an SVG file.
# Copyright (c) 2026 OpenXTalk.org
# License: MIT OR Apache-2.0, as libreXTalk. Drawn for it; none of HyperCard's own pictures are here.
`;

/**
 * Drawing programs write black as #231F20 or #010101, and now and then white
 * as #FBFBFB. These are icons in two colors, so those become exact; a gray or
 * a color that is really meant stays.
 */
function pureColors(svg) {
  return svg.replace(/#([0-9a-f]{6})\b/gi, (all, hex) => {
    const parts = [0, 2, 4].map((i) => parseInt(hex.slice(i, i + 2), 16));
    if (parts.every((p) => p <= 0x28)) return "#000";
    return parts.every((p) => p >= 0xf8) ? "#fff" : all;
  });
}

/**
 * 14.700000000000001 is a sum's rounding: three decimals are far finer than
 * a pixel. One stays after the point, as what follows can begin with ".5".
 */
function shortNumbers(svg) {
  return svg.replace(/\d*\.\d{7,}/g, (n) => Number(n).toFixed(3).replace(/(\.\d+?)0+$/, "$1"));
}

/** Only the drawing, 32 by 32 as HyperCard's icons are. */
export function cleaned(svg) {
  let s = svg
    .replace(/<\?xml[\s\S]*?\?>|<!DOCTYPE[^>]*>|<!--[\s\S]*?-->/g, "")
    .replace(/<title>[\s\S]*?<\/title>|<desc>[\s\S]*?<\/desc>|<metadata[\s\S]*?<\/metadata>/g, "")
    .replace(/<image\b[^>]*?(?:\/>|>[\s\S]*?<\/image>)/g, "")
    .replace(/\s(?:data-name|xml:space|xmlns:xlink|baseProfile|version)="[^"]*"/g, "")
    .replace(/\s+/g, " ")
    .replace(/> </g, "><")
    .trim();
  // Names nothing points to.
  const used = new Set([...s.matchAll(/url\(#([^)]+)\)|href="#([^"]+)"/g)].map((m) => m[1] ?? m[2]));
  s = s.replace(/\sid="([^"]*)"/g, (all, id) => (used.has(id) ? all : ""));
  for (let before = ""; before !== s; ) {
    before = s;
    s = s.replace(/<(g|defs)\b[^>]*>\s*<\/\1>|<(?:g|defs)\b[^>]*\/>/g, "");
  }
  s = shortNumbers(pureColors(s));
  const root = /^<svg\b[^>]*>/.exec(s)?.[0];
  const box = root && /viewBox="([^"]+)"/.exec(root)?.[1];
  if (!box) throw new Error("it isn't an SVG file with a viewBox");
  if (/<(?:script|foreignObject|image)\b|\son\w+=|href="(?!#)/i.test(s)) throw new Error("it has more than a drawing");
  return s.replace(root, `<svg xmlns="http://www.w3.org/2000/svg" width="32" height="32" viewBox="${box}">`);
}

/** The pack's text from [number, name, svg] rows, and where they are from. */
export function iconPack(rows, from = "") {
  const seen = new Set();
  const lines = [...rows].sort((a, b) => a[0] - b[0]).map(([number, name, svg]) => {
    if (seen.has(number)) throw new Error(`Two files have the number ${number}`);
    seen.add(number);
    return ["hypercard", number, name, cleaned(svg)].join("\t");
  });
  return `${LICENSE}${from && `# From ${from}\n`}${lines.join("\n")}\n`;
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  let [folder, ...leave] = process.argv.slice(2);
  let from = "";
  let clone = "";
  if (folder === "--update") {
    clone = mkdtempSync(join(tmpdir(), "classic-icons-"));
    execFileSync("git", ["clone", "--quiet", "--depth", "1", REPOSITORY, clone], { stdio: "inherit" });
    const commit = execFileSync("git", ["-C", clone, "rev-parse", "--short=12", "HEAD"], { encoding: "utf8" }).trim();
    from = `${REPOSITORY} at ${commit}`;
    folder = join(clone, "icons");
  }
  if (!folder) throw new Error("Usage: node tools/hypercard-icons.mjs <folder> [file to leave out]...");
  // Names that can't be a file's, as Windows allows no "?" there.
  const names = new Map();
  if (existsSync(join(folder, "names.tsv"))) {
    for (const line of readFileSync(join(folder, "names.tsv"), "utf8").split(/\r?\n/)) {
      const [number, name] = line.split("\t");
      if (name && /^-?\d+$/.test(number)) names.set(Number(number), name.trim());
    }
  }
  const rows = [];
  for (const file of readdirSync(folder)) {
    if (!file.endsWith(".svg") || leave.includes(file)) continue;
    // The Mac system's own are below 0: "-3970 - Font Suitcase.svg".
    const m = /^(-?\d+)(?:\s+-\s*(.*?))?\s*\.svg$/.exec(file);
    if (!m) throw new Error(`${file}: its name doesn't start with a number`);
    rows.push([Number(m[1]), names.get(Number(m[1])) ?? (m[2] ?? "").replace(/\s+/g, " "), readFileSync(join(folder, file), "utf8")]);
  }
  const text = iconPack(rows, from);
  if (clone) rmSync(clone, { recursive: true, force: true });
  writeFileSync(fileURLToPath(new URL("../web/pictures/hypercard.tsv", import.meta.url)), text);
  console.log(`${rows.length} icons, ${Math.round(text.length / 1024)} KB`);
}
