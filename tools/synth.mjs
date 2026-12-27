// synth.mjs: the web page's General MIDI instruments (SBK-14) as the script
// xt-synth.js, which a page loads when a stack first plays an instrument
// (web/music.mjs). The license goes with it wherever it goes.

import { readFile } from "node:fs/promises";
import { at } from "./bundler.mjs";

const FOLDER = "web/vendor/webaudio-tinysynth";

/** The synthesizer's text, with its license before it. */
export async function synthText() {
  const [code, license] = await Promise.all(["webaudio-tinysynth.min.js", "LICENSE"].map((f) => readFile(at(`${FOLDER}/${f}`), "utf8")));
  if (license.includes("*/")) throw new Error("The license can't be a comment");
  return `/* webaudio-tinysynth 1.1.4, by g200kg (Tatsuya Shinyagaito), unchanged.\nhttps://github.com/g200kg/webaudio-tinysynth\n\n${license.trim()}\n*/\n${code.trim()}\n`;
}

/** xt-synth.js. */
export async function synthScript() {
  return `globalThis.xtSynthText = ${JSON.stringify(await synthText()).replaceAll("<", "\\u003c")};\n`;
}
