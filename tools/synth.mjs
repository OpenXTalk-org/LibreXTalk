// synth.mjs: the web page's General MIDI instruments (SBK-14) as the script
// xt-synth.js, which a page loads when a stack first plays an instrument
// (web/music.mjs). The license goes with it wherever it goes.
//
// And the player for sound banks (SBK-2) as xt-soundbank.js, once it is built:
//   cargo build -p xt-synth --profile wasm-release --target wasm32-unknown-unknown

import { readFile } from "node:fs/promises";
import { gzipSync } from "node:zlib";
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

/** The sound bank player: its license, then on the last line the module,
 *  gzipped and in base64. Null if it hasn't been built. */
export async function bankText() {
  const bytes = await readFile(at("target/wasm32-unknown-unknown/wasm-release/xt_synth.wasm")).catch(() => null);
  if (!bytes) return null;
  const license = await readFile(at("crates/xt-synth/LICENSE-rustysynth.txt"), "utf8");
  return `RustySynth 1.3.8, by Nobuaki Tanaka.\nhttps://github.com/sinshu/rustysynth\n\n${license.trim()}\n\n${gzipSync(bytes, { level: 9 }).toString("base64")}`;
}

/** xt-soundbank.js, or null. */
export async function bankScript() {
  const text = await bankText();
  return text && `globalThis.xtSoundBankText = ${JSON.stringify(text).replaceAll("<", "\\u003c")};\n`;
}
