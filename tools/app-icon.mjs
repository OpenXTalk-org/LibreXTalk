#!/usr/bin/env node
// app-icon.mjs: libreXTalk's icon in every form the apps and pages need
// (STA-33), from its two drawings:
//
//   web/icon/librextalk.svg          with the letters LXT
//   web/icon/librextalk-small.svg    without them, as they can't be read small
//
//   node tools/app-icon.mjs          on a Mac (its iconutil makes the .icns)
//
// It writes beside them, and the results are kept in the repository, so that
// building an app needs neither a Mac nor Chrome:
//
//   librextalk.icns          the Mac app
//   librextalk-small.icns    a standalone's Mac app
//   librextalk.ico           the Windows program (apps/xt-app/build.rs)
//   window.rgba              64 x 64 bare pixels: windows on Windows and Linux
//   favicon.png              the web pages
//   librextalk-256.png       the README

import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { at } from "./bundler.mjs";
import { Browser, findChrome } from "./cdp.mjs";

const folder = at("web/icon");
const drawing = (name) => readFileSync(join(folder, name)).toString("base64");
const drawings = { full: drawing("librextalk.svg"), small: drawing("librextalk-small.svg") };

const dir = mkdtempSync(join(tmpdir(), "xt-icon-"));
const blank = join(dir, "blank.html");
writeFileSync(blank, "<!doctype html><title>icon</title>");
const browser = await Browser.launch({ chrome: findChrome() });
try {
  const page = await browser.open(`file://${blank}`);
  /**
   * A drawing at a size, as base64: a PNG, or its bare RGBA pixels. `fill`
   * is how much of the square it takes.
   */
  const draw = async (which, size, { fill = 1, pixels = false } = {}) =>
    Buffer.from(
      await page.eval(`(async () => {
        const image = new Image();
        image.src = "data:image/svg+xml;base64,${drawings[which]}";
        await image.decode();
        const canvas = new OffscreenCanvas(${size}, ${size});
        const c = canvas.getContext("2d");
        const side = ${size * fill}, edge = (${size} - side) / 2;
        c.drawImage(image, edge, edge, side, side);
        const bytes = ${pixels}
          ? new Uint8Array(c.getImageData(0, 0, ${size}, ${size}).data)
          : new Uint8Array(await (await canvas.convertToBlob({ type: "image/png" })).arrayBuffer());
        let text = "";
        for (const b of bytes) text += String.fromCharCode(b);
        return btoa(text);
      })()`),
      "base64",
    );

  // macOS: each size also at twice the pixels. Up to 32 points the letters
  // can't be read, whatever the pixels. A little room around, as the icons
  // beside it in the Dock have.
  const icns = async (out, big) => {
    const set = join(dir, "icon.iconset");
    mkdirSync(set);
    for (const points of [16, 32, 128, 256, 512]) {
      for (const scale of [1, 2]) {
        const png = await draw(points <= 32 ? "small" : big, points * scale, { fill: points <= 32 ? 1 : 0.9 });
        writeFileSync(join(set, `icon_${points}x${points}${scale === 2 ? "@2x" : ""}.png`), png);
      }
    }
    execFileSync("iconutil", ["--convert", "icns", "--output", join(folder, out), set]);
    rmSync(set, { recursive: true });
  };
  await icns("librextalk.icns", "full");
  await icns("librextalk-small.icns", "small");

  // Windows: an .ico is a table of pictures, which may be PNGs.
  const sizes = [16, 24, 32, 48, 64, 128, 256];
  const pictures = [];
  for (const size of sizes) pictures.push(await draw(size <= 32 ? "small" : "full", size));
  const head = Buffer.alloc(6 + 16 * sizes.length);
  head.writeUInt16LE(1, 2); // an icon, not a cursor
  head.writeUInt16LE(sizes.length, 4);
  let offset = head.length;
  sizes.forEach((size, i) => {
    const entry = 6 + 16 * i;
    head.writeUInt8(size % 256, entry); // 0 stands for 256
    head.writeUInt8(size % 256, entry + 1);
    head.writeUInt16LE(1, entry + 4); // planes
    head.writeUInt16LE(32, entry + 6); // bits a pixel
    head.writeUInt32LE(pictures[i].length, entry + 8);
    head.writeUInt32LE(offset, entry + 12);
    offset += pictures[i].length;
  });
  writeFileSync(join(folder, "librextalk.ico"), Buffer.concat([head, ...pictures]));

  writeFileSync(join(folder, "window.rgba"), await draw("small", 64, { pixels: true }));
  writeFileSync(join(folder, "favicon.png"), await draw("small", 32));
  writeFileSync(join(folder, "librextalk-256.png"), await draw("full", 256));
} finally {
  await browser.close();
  rmSync(dir, { recursive: true, force: true });
}
console.log(`Wrote the icon's files in ${folder}.`);
