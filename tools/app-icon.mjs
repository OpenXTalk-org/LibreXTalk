#!/usr/bin/env node
// app-icon.mjs: libreXTalk's icon in every form the apps and pages need
// (STA-33), from its pictures:
//
//   web/icon/librextalk.jpg    a robot's hand writing on a stack of cards
//   web/icon/hand-small.svg    a person's hand, for the apps people build
//   web/icon/hand.svg          the same with letters: the other icon, not used
//
//   node tools/app-icon.mjs    on a Mac (its iconutil makes the .icns)
//
// It writes beside them, and the results are kept in the repository, so that
// building an app needs neither a Mac nor Chrome:
//
//   librextalk.icns          the Mac app
//   standalone.icns          a standalone's Mac app
//   librextalk.ico           the Windows program (apps/xt-app/build.rs)
//   window.rgba              64 x 64 bare pixels: windows on Windows and Linux
//   favicon.png              the web pages
//   librextalk-256.png       the README
//
// and the About box's picture, into web/ide/about.xtstack.html (IDE-21).

import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { at } from "./bundler.mjs";
import { Browser, findChrome } from "./cdp.mjs";

const folder = at("web/icon");
const data = (name, type) => `data:${type};base64,${readFileSync(join(folder, name)).toString("base64")}`;
const pictures = { robot: data("librextalk.jpg", "image/jpeg"), hand: data("hand-small.svg", "image/svg+xml") };

/**
 * How the picture is helped at a size it will be seen at, in points: its
 * letters have dark faces, which disappear when small, so they are lit; and
 * from 32 down the background is darkened and the cards, hand, and ring
 * brightened, as everything runs together.
 */
const help = (points) => (points <= 16 ? { lit: true, contrast: 1 } : points <= 32 ? { lit: true, contrast: 0.6 } : { lit: points <= 64, contrast: 0 });

/**
 * Runs in the page: draws `picture` at `size` pixels, and gives back a PNG or
 * bare RGBA pixels as base64. `square` is for a picture that needs macOS's
 * rounded square cut out of it. Shapes are in thousandths of the picture.
 */
async function drawIn({ picture, size, square, lit, contrast, pixels, edge }) {
  const load = async (address) => {
    const image = new Image();
    image.src = address;
    await image.decode();
    return image;
  };
  const N = 1024;
  const shapes = (inside) => load("data:image/svg+xml;base64," + btoa(`<svg xmlns="http://www.w3.org/2000/svg" width="${N}" height="${N}" viewBox="0 0 1000 1000">${inside}</svg>`));
  let from = await load(picture);
  if (lit) {
    const whole = new OffscreenCanvas(N, N);
    const c = whole.getContext("2d");
    if (contrast) c.filter = `contrast(${1 + 0.5 * contrast}) saturate(1.15) brightness(${1 + 0.12 * contrast})`;
    c.drawImage(from, 0, 0, N, N);
    c.filter = "none";
    if (contrast) {
      const blur = `filter="url(#b)"`;
      c.drawImage(
        await shapes(`<defs><filter id="b"><feGaussianBlur stdDeviation="9"/></filter><clipPath id="in"><circle cx="513" cy="482" r="385"/></clipPath></defs>
          <!-- darker: outside the ring, and behind the cards -->
          <path d="M0 0H1000V1000H0ZM513 92A390 390 0 1 0 514 92Z" fill="#05061c" fill-rule="evenodd" opacity="${0.62 * contrast}"/>
          <g clip-path="url(#in)"><path d="M100 80H930V330L822 322 560 183 190 395 196 660 480 800 480 900H100Z" fill="#0a0830" opacity="${0.5 * contrast}" ${blur}/></g>
          <!-- brighter: the top card, the ring, the hand, and the pen -->
          <path d="M196 400L556 186 640 218 520 250 430 360 428 430 560 470 620 492 480 566Z" fill="#fff" opacity="${0.72 * contrast}" ${blur}/>
          <circle cx="513" cy="482" r="390" fill="none" stroke="#fff4cf" stroke-width="${26 + 16 * contrast}" opacity=".95"/>
          <path d="M600 275L690 300 860 470 1000 520 1000 640 900 590 720 520 600 470 450 400 430 365 480 350 560 385Z" fill="#1fd8ff" opacity="${0.38 * contrast}" ${blur}/>
          <path d="M440 415L655 172" stroke="#ffb13d" stroke-width="${24 * contrast}" stroke-linecap="round"/>`),
        0,
        0,
      );
    }
    const letters = [
      "150,739 228,739 196,862 290,862 276,903 88,903",
      "357,698 456,698 516,745 580,698 680,698 572,785 725,904 592,904 517,838 442,902 308,902 460,787",
      "707,739 930,739 938,772 854,772 905,903 815,904 795,775 711,775",
    ];
    const each = (look) => letters.map((points) => `<polygon points="${points}" ${look}/>`).join("");
    c.drawImage(
      await shapes(`<defs><linearGradient id="f" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#e8ffff"/><stop offset="1" stop-color="${contrast ? "#9df4ff" : "#35e6ff"}"/></linearGradient></defs>
        <g stroke-linejoin="round" transform="translate(515 905) scale(1.05) translate(-515 -905)">${each(`fill="#070b2a" stroke="#070b2a" stroke-width="${contrast ? 60 : 44}"`)}${each(`fill="url(#f)"`)}</g>`),
      0,
      0,
    );
    from = whole;
  }
  const canvas = new OffscreenCanvas(size, size);
  const c = canvas.getContext("2d");
  c.imageSmoothingQuality = "high";
  const side = size - 2 * size * edge;
  if (square) {
    c.beginPath();
    c.roundRect(size * edge, size * edge, side, side, side * 0.225);
    c.clip();
  }
  c.drawImage(from, size * edge, size * edge, side, side);
  if (square) {
    // Light from above, as on OpenXTalk's icon: a soft white glow along the
    // inside of the edge and a fine bright line on it, both fading away down
    // the sides. Drawn on a canvas of its own, to fade them together.
    const rim = new OffscreenCanvas(size, size);
    const r = rim.getContext("2d");
    const round = () => {
      r.beginPath();
      r.roundRect(size * edge, size * edge, side, side, side * 0.225);
    };
    round();
    r.clip();
    r.strokeStyle = "#d3e2ff";
    for (const [width, blur, strength] of [[0.11, 0.03, 0.72], [0.008, 0.002, 0.45]]) {
      r.filter = `blur(${side * blur}px)`;
      r.globalAlpha = strength;
      r.lineWidth = Math.max(side * width, 1);
      round();
      r.stroke();
    }
    r.filter = "none";
    r.globalAlpha = 1;
    r.globalCompositeOperation = "destination-in";
    const down = r.createLinearGradient(0, size * edge, 0, size * edge + side * 0.5);
    for (const [at, a] of [[0, 1], [0.25, 0.7], [0.6, 0.2], [1, 0]]) down.addColorStop(at, `rgba(0,0,0,${a})`);
    r.fillStyle = down;
    r.fillRect(0, 0, size, size);
    c.globalAlpha = size <= 32 ? 0.6 : 0.85;
    c.drawImage(rim, 0, 0);
    c.globalAlpha = 1;
  }
  if (contrast) {
    // Shrinking this far softens everything, so the small sizes are
    // sharpened (each pixel moved away from the average of those around it),
    // and their blues made lighter: the hand and cards are mostly blue, and
    // a deep blue looks nearly black at this size.
    const image = c.getImageData(0, 0, size, size);
    const old = image.data.slice();
    // Less at 16 pixels, where it would turn the thin ring into speckles.
    const amount = size < 24 ? 0.4 : 0.55 + 0.35 * contrast;
    for (let y = 0; y < size; y++) {
      for (let x = 0; x < size; x++) {
        const i = (y * size + x) * 4;
        if (!old[i + 3]) continue;
        const now = [0, 1, 2].map((k) => {
          let sum = 0;
          for (const [dx, dy] of [[1, 0], [-1, 0], [0, 1], [0, -1]]) {
            const j = ((y + dy) * size + x + dx) * 4;
            const inside = x + dx >= 0 && x + dx < size && y + dy >= 0 && y + dy < size && old[j + 3] > 127;
            sum += old[(inside ? j : i) + k];
          }
          return Math.min(255, Math.max(0, old[i + k] + amount * (old[i + k] - sum / 4)));
        });
        const [r, , b] = now;
        // How blue it is; the background, blue but dark, hardly counts.
        const blue = (Math.max(0, b - r) / 255) * Math.min(1, b / 170);
        const light = [120, 225, 255];
        for (let k = 0; k < 3; k++) image.data[i + k] = now[k] + (Math.max(light[k], now[k]) - now[k]) * blue * 0.5;
      }
    }
    c.putImageData(image, 0, 0);
  }
  const bytes = pixels ? new Uint8Array(c.getImageData(0, 0, size, size).data) : new Uint8Array(await (await canvas.convertToBlob({ type: "image/png" })).arrayBuffer());
  let text = "";
  for (const b of bytes) text += String.fromCharCode(b);
  return btoa(text);
}

const dir = mkdtempSync(join(tmpdir(), "xt-icon-"));
const blank = join(dir, "blank.html");
writeFileSync(blank, "<!doctype html><title>icon</title>");
const browser = await Browser.launch({ chrome: findChrome() });
try {
  const page = await browser.open(`file://${blank}`);
  const draw = async (which, size, points, { edge = 0.03, pixels = false } = {}) => {
    const robot = which === "robot";
    const how = { picture: pictures[which], size, square: robot, edge, pixels, ...(robot ? help(points) : { lit: false, contrast: 0 }) };
    return Buffer.from(await page.eval(`(${drawIn})(${JSON.stringify(how)})`), "base64");
  };

  // macOS: each size also at twice the pixels, with a little room around, as
  // the icons beside it in the Dock have.
  const icns = async (out, which) => {
    const set = join(dir, "icon.iconset");
    mkdirSync(set);
    for (const points of [16, 32, 128, 256, 512]) {
      for (const scale of [1, 2]) {
        const png = await draw(which, points * scale, points, { edge: points <= 32 ? 0.03 : 0.08 });
        writeFileSync(join(set, `icon_${points}x${points}${scale === 2 ? "@2x" : ""}.png`), png);
      }
    }
    execFileSync("iconutil", ["--convert", "icns", "--output", join(folder, out), set]);
    rmSync(set, { recursive: true });
  };
  await icns("librextalk.icns", "robot");
  await icns("standalone.icns", "hand");

  // Windows: an .ico is a table of pictures, which may be PNGs.
  const sizes = [16, 24, 32, 48, 64, 128, 256];
  const images = [];
  for (const size of sizes) images.push(await draw("robot", size, size));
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
    head.writeUInt32LE(images[i].length, entry + 8);
    head.writeUInt32LE(offset, entry + 12);
    offset += images[i].length;
  });
  writeFileSync(join(folder, "librextalk.ico"), Buffer.concat([head, ...images]));

  writeFileSync(join(folder, "window.rgba"), await draw("robot", 64, 32, { pixels: true }));
  writeFileSync(join(folder, "favicon.png"), await draw("robot", 32, 16));
  writeFileSync(join(folder, "librextalk-256.png"), await draw("robot", 256, 256));

  // The About box: the picture in the middle, its sides fading into the
  // colors at its edges. Twice the size it is shown at, for sharp screens.
  const wide = await page.eval(`(async () => {
    const image = new Image();
    image.src = ${JSON.stringify(pictures.robot)};
    await image.decode();
    const W = 960, H = 500, side = 560, left = (W - side) / 2;
    const middle = new OffscreenCanvas(W, H), m = middle.getContext("2d");
    m.imageSmoothingQuality = "high";
    m.drawImage(image, left, -32, side, side);
    m.globalCompositeOperation = "destination-in";
    const fade = m.createLinearGradient(left, 0, left + side, 0);
    for (const [at, a] of [[0, 0], [0.11, 1], [0.9, 1], [1, 0]]) fade.addColorStop(at, "rgba(0,0,0," + a + ")");
    m.fillStyle = fade;
    m.fillRect(0, 0, W, H);
    const all = new OffscreenCanvas(W, H), c = all.getContext("2d");
    c.fillStyle = "rgb(10,9,38)";
    c.fillRect(0, 0, W, H);
    c.filter = "blur(40px) brightness(0.55)";
    c.drawImage(image, -60, -32, W + 120, side);
    c.filter = "none";
    c.drawImage(middle, 0, 0);
    // Into the card's color at the bottom, where the text begins.
    const down = c.createLinearGradient(0, H - 70, 0, H);
    down.addColorStop(0, "rgba(10,9,38,0)");
    down.addColorStop(1, "rgb(10,9,38)");
    c.fillStyle = down;
    c.fillRect(0, H - 70, W, 70);
    const bytes = new Uint8Array(await (await all.convertToBlob({ type: "image/jpeg", quality: 0.86 })).arrayBuffer());
    let text = "";
    for (const b of bytes) text += String.fromCharCode(b);
    return btoa(text);
  })()`);
  const about = at("web/ide/about.xtstack.html");
  const lines = wide.match(/.{1,76}/g).map((l) => "        " + l).join("\n");
  writeFileSync(
    about,
    readFileSync(about, "utf8").replace(/(name="Logo"[^>]*>\s*<xt-prop name="text" type="data">\n)[\s\S]*?(\n\s*<\/xt-prop>)/, (_, a, b) => a + lines + b),
  );
} finally {
  await browser.close();
  rmSync(dir, { recursive: true, force: true });
}
console.log(`Wrote the icon's files in ${folder}.`);
