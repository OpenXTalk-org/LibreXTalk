#!/usr/bin/env node
// tour-font.mjs: makes "Tour Pixels", the small font the Tour's Fonts card
// keeps in the stack (FNT-10), and puts it there. Drawn for libreXTalk, so
// that the Tour carries no one else's font.
//
//   node tools/tour-font.mjs
//
// Each letter is drawn below in rows of five dots: seven from the top to the
// line letters stand on, and two under it for those that hang down.

import { readFileSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { fontFile, nameTable, words } from "./font-file.mjs";

const letters = {
  A: ".###. #...# #...# ##### #...# #...# #...#",
  B: "####. #...# #...# ####. #...# #...# ####.",
  C: ".###. #...# #.... #.... #.... #...# .###.",
  D: "####. #...# #...# #...# #...# #...# ####.",
  E: "##### #.... #.... ####. #.... #.... #####",
  F: "##### #.... #.... ####. #.... #.... #....",
  G: ".###. #...# #.... #.### #...# #...# .###.",
  H: "#...# #...# #...# ##### #...# #...# #...#",
  I: "###.. .#... .#... .#... .#... .#... ###..",
  J: "..### ...#. ...#. ...#. ...#. #..#. .##..",
  K: "#...# #..#. #.#.. ##... #.#.. #..#. #...#",
  L: "#.... #.... #.... #.... #.... #.... #####",
  M: "#...# ##.## #.#.# #.#.# #...# #...# #...#",
  N: "#...# ##..# #.#.# #.#.# #..## #...# #...#",
  O: ".###. #...# #...# #...# #...# #...# .###.",
  P: "####. #...# #...# ####. #.... #.... #....",
  Q: ".###. #...# #...# #...# #.#.# #..#. .##.#",
  R: "####. #...# #...# ####. #.#.. #..#. #...#",
  S: ".#### #.... #.... .###. ....# ....# ####.",
  T: "##### ..#.. ..#.. ..#.. ..#.. ..#.. ..#..",
  U: "#...# #...# #...# #...# #...# #...# .###.",
  V: "#...# #...# #...# #...# .#.#. .#.#. ..#..",
  W: "#...# #...# #...# #.#.# #.#.# ##.## #...#",
  X: "#...# #...# .#.#. ..#.. .#.#. #...# #...#",
  Y: "#...# #...# .#.#. ..#.. ..#.. ..#.. ..#..",
  Z: "##### ....# ...#. ..#.. .#... #.... #####",
  a: "..... ..... .###. ....# .#### #...# .####",
  b: "#.... #.... ####. #...# #...# #...# ####.",
  c: "..... ..... .###. #.... #.... #.... .###.",
  d: "....# ....# .#### #...# #...# #...# .####",
  e: "..... ..... .###. #...# ##### #.... .###.",
  f: "..##. .#... ####. .#... .#... .#... .#...",
  g: "..... ..... .#### #...# #...# #...# .#### ....# .###.",
  h: "#.... #.... ####. #...# #...# #...# #...#",
  i: "#.... ..... #.... #.... #.... #.... #....",
  j: "..#.. ..... ..#.. ..#.. ..#.. ..#.. ..#.. ..#.. ##...",
  k: "#.... #.... #..#. #.#.. ##... #.#.. #..#.",
  l: "#.... #.... #.... #.... #.... #.... .#...",
  m: "..... ..... ##.#. #.#.# #.#.# #.#.# #.#.#",
  n: "..... ..... ####. #...# #...# #...# #...#",
  o: "..... ..... .###. #...# #...# #...# .###.",
  p: "..... ..... ####. #...# #...# #...# ####. #.... #....",
  q: "..... ..... .#### #...# #...# #...# .#### ....# ....#",
  r: "..... ..... #.##. ##... #.... #.... #....",
  s: "..... ..... .#### #.... .###. ....# ####.",
  t: ".#... .#... ####. .#... .#... .#... ..##.",
  u: "..... ..... #...# #...# #...# #...# .####",
  v: "..... ..... #...# #...# #...# .#.#. ..#..",
  w: "..... ..... #.#.# #.#.# #.#.# #.#.# .#.#.",
  x: "..... ..... #...# .#.#. ..#.. .#.#. #...#",
  y: "..... ..... #...# #...# #...# #...# .#### ....# .###.",
  z: "..... ..... ##### ...#. ..#.. .#... #####",
  0: ".###. #...# #..## #.#.# ##..# #...# .###.",
  1: ".#... ##... .#... .#... .#... .#... ###..",
  2: ".###. #...# ....# ...#. ..#.. .#... #####",
  3: "####. ....# ....# .###. ....# ....# ####.",
  4: "...#. ..##. .#.#. #..#. ##### ...#. ...#.",
  5: "##### #.... ####. ....# ....# #...# .###.",
  6: ".###. #.... #.... ####. #...# #...# .###.",
  7: "##### ....# ...#. ..#.. ..#.. ..#.. ..#..",
  8: ".###. #...# #...# .###. #...# #...# .###.",
  9: ".###. #...# #...# .#### ....# ....# .###.",
  "!": "#.... #.... #.... #.... #.... ..... #....",
  '"': "#.#.. #.#.. ..... ..... ..... ..... .....",
  "#": ".#.#. .#.#. ##### .#.#. ##### .#.#. .#.#.",
  $: "..#.. .#### #.#.. .###. ..#.# ####. ..#..",
  "%": "##..# ##..# ...#. ..#.. .#... #..## #..##",
  "&": ".##.. #..#. #.#.. .#... #.#.# #..#. .##.#",
  "'": "#.... #.... ..... ..... ..... ..... .....",
  "(": ".#... #.... #.... #.... #.... #.... .#...",
  ")": "#.... .#... .#... .#... .#... .#... #....",
  "*": "..... #.#.. .#... ###.. .#... #.#.. .....",
  "+": "..... ..#.. ..#.. ##### ..#.. ..#.. .....",
  ",": "..... ..... ..... ..... ..... .#... .#... #....",
  "-": "..... ..... ..... ####. ..... ..... .....",
  ".": "..... ..... ..... ..... ..... ..... #....",
  "/": "....# ....# ...#. ..#.. .#... #.... #....",
  ":": "..... ..... #.... ..... ..... ..... #....",
  ";": "..... ..... .#... ..... ..... .#... .#... #....",
  "<": "...#. ..#.. .#... #.... .#... ..#.. ...#.",
  "=": "..... ..... ####. ..... ####. ..... .....",
  ">": "#.... .#... ..#.. ...#. ..#.. .#... #....",
  "?": ".###. #...# ....# ...#. ..#.. ..... ..#..",
  "@": ".###. #...# #.### #.#.# #.### #.... .###.",
  "[": "##... #.... #.... #.... #.... #.... ##...",
  "\\": "#.... #.... .#... ..#.. ...#. ....# ....#",
  "]": "##... .#... .#... .#... .#... .#... ##...",
  "^": "..#.. .#.#. #...# ..... ..... ..... .....",
  _: "..... ..... ..... ..... ..... ..... ..... #####",
  "`": "#.... .#... ..... ..... ..... ..... .....",
  "{": "..#.. .#... .#... #.... .#... .#... ..#..",
  "|": "#.... #.... #.... #.... #.... #.... #....",
  "}": "#.... .#... .#... ..#.. .#... .#... #....",
  "~": "..... ..... .#..# #.##. ..... ..... .....",
};

const DOT = 100; // units; the em is ten dots
const first = 32, last = 126;

/** A letter's outline: a box for each run of dots in a row. */
function outline(rows) {
  const boxes = rows.flatMap((row, y) => [...row.matchAll(/#+/g)].map((run) => [run.index, 7 - y, run[0].length]));
  if (!boxes.length) return { data: [], points: 0, boxes: 0, wide: 0 };
  const ends = [], flags = [], xs = [], ys = [];
  let x = 0, y = 0;
  // A step is a byte with its sign in the flag, two bytes, or nothing.
  const step = (by, short, same, list) => {
    if (by === 0) return same;
    if (Math.abs(by) < 256) return list.push(Math.abs(by)), short | (by > 0 ? same : 0);
    return list.push(...words(by)), 0;
  };
  for (const [left, top, length] of boxes) {
    for (const [px, py] of [[left, top - 1], [left, top], [left + length, top], [left + length, top - 1]]) {
      flags.push(1 | step(px * DOT - x, 2, 16, xs) | step(py * DOT - y, 4, 32, ys));
      [x, y] = [px * DOT, py * DOT];
    }
    ends.push(flags.length - 1);
  }
  const wide = Math.max(...boxes.map(([l, , n]) => l + n));
  const low = Math.min(...boxes.map(([, t]) => t - 1)), high = Math.max(...boxes.map(([, t]) => t));
  const data = [...words(boxes.length, 0, low * DOT, wide * DOT, high * DOT, ...ends, 0), ...flags, ...xs, ...ys];
  while (data.length % 4) data.push(0);
  return { data, points: flags.length, boxes: boxes.length, wide };
}

export function tourFont(family = "Tour Pixels") {
  // First the box shown for a letter that isn't here, then each letter.
  const shapes = ["##### #...# #...# #...# #...# #...# #####".split(" ")];
  for (let c = first; c <= last; c++) shapes.push((letters[String.fromCharCode(c)] ?? "").split(" "));
  const glyphs = shapes.map(outline);
  const glyf = [], loca = [0], hmtx = [];
  for (const { data, wide } of glyphs) {
    glyf.push(...data);
    loca.push(glyf.length / 2);
    hmtx.push(...words((wide ? wide + 1 : 4) * DOT, 0));
  }
  const most = (key) => Math.max(...glyphs.map((g) => g[key]));
  return fontFile({
    "OS/2": [
      ...words(4, 560, 400, 5, 0, 500, 500, 0, 0, 500, 500, 0, 0, 50, 350, 0), ...Array(10).fill(0), ...words(0, 1), ...Array(12).fill(0),
      ...[..."LXTK"].map((c) => c.charCodeAt(0)), ...words(0x40, first, last, 8 * DOT, -2 * DOT, 0, 8 * DOT, 2 * DOT, 0, 1, 0, 0, 5 * DOT, 7 * DOT, 0, 32, 1),
    ],
    cmap: words(0, 1, 3, 1, 0, 12, 4, 32, 0, 4, 4, 1, 0, last, 0xffff, 0, first, 0xffff, 1 - first, 1, 0, 0),
    glyf,
    head: [...words(1, 0, 1, 0, 0, 0, 0x5f0f, 0x3cf5, 11, 10 * DOT), ...Array(16).fill(0), ...words(0, -2 * DOT, 5 * DOT, 7 * DOT, 0, 10, 2, 0, 0)],
    hhea: [...words(1, 0, 8 * DOT, -2 * DOT, 0, 6 * DOT), ...Array(22).fill(0), ...words(glyphs.length)],
    hmtx,
    loca: words(...loca),
    maxp: words(1, 0, glyphs.length, most("points"), most("boxes"), 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0),
    name: nameTable(family, [[0, "Made for libreXTalk"], [13, "MIT OR Apache-2.0"]]),
    post: [...words(3, 0, 0, 0, -DOT, DOT / 2), ...Array(20).fill(0)],
  });
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const tour = fileURLToPath(new URL("../web/tour.xtstack.html", import.meta.url));
  const text = readFileSync(tour, "utf8");
  const lines = Buffer.from(tourFont()).toString("base64").match(/.{1,76}/g).map((l) => `    ${l}`).join("\n");
  const set = /(<xt-prop name="xtfonts" at="\[&quot;Tour Pixels\.ttf&quot;\]" type="data">\n)[\s\S]*?(\n\s*<\/xt-prop>)/;
  if (!set.test(text)) throw new Error("The Tour has no place for its font, Tour Pixels.ttf.");
  writeFileSync(tour, text.replace(set, (_, a, b) => a + lines + b));
  console.log(`Put the font in ${tour}.`);
}
