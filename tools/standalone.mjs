#!/usr/bin/env node
// standalone.mjs: build a stack into a standalone app (CLAUDE.md 5.18, R7).
//
//   cargo build -p xt-wasm --profile wasm-release --target wasm32-unknown-unknown
//   node tools/standalone.mjs Game.xtstack.html            writes Game.html
//   node tools/standalone.mjs Game.xtstack.html out.html
//
// Game.html is ONE file holding the player page, the engine, and the
// stack: open it in any current browser, offline (STA-1).
//
//   cargo build --release --manifest-path apps/xt-app/Cargo.toml
//   node tools/standalone.mjs --native Game.xtstack.html   writes Game.app,
//                                                          Game.exe, or Game
//
// --native wraps the same page in a native program that shows it in the
// system's own web view (STA-3): on macOS an app bundle, Game.app, with the
// page in its Resources folder; on Windows and Linux one executable with the
// page appended. Build it on the system it is for.
//
//   node tools/standalone.mjs --ide [--one-window] [out]
//                                            writes libreXTalk.app (or .exe)
//
// --ide wraps the development page instead of a stack: the IDE as a native
// program, each stack in a window of its own (STA-19), with the
// dictionary's page carried inside for Help > Dictionary (IDE-1).
// --one-window keeps every stack in the IDE's one window instead, as the
// browser page does, for those who prefer it (STA-23): a separate app,
// "libreXTalk One Window", with an id of its own, beside the other.
//
// --allow-shell, with --native, lets the stack's scripts run shell commands
// (SHL-2) without asking whoever runs it. The IDE never starts with them:
// the person turns them on, with File > Allow Shell Commands.
//
// --icon picture.icns gives the Mac app an icon of its own (STA-33); without
// it a standalone has libreXTalk's, without the letters. On Windows and Linux
// the program always has libreXTalk's.
//
// The app carries only those of MetaCard's icons, patterns, and cursors that
// the stack uses (PIC-2). --all-pictures carries them all, for a stack that
// finds them in a way its file doesn't show, as with `do`.
//
// The stack is a libreXTalk stack file (.xtstack.html) or a script-only
// stack (.livecodescript, .oxtscript); a binary OpenXTalk stack can be
// opened in libreXTalk and saved as .xtstack.html first.

import { execFileSync } from "node:child_process";
import { copyFile, mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { basename, join, resolve } from "node:path";
import { at, buildPage, iconSets, idePage, PICTURES } from "./bundler.mjs";
import { usesDatabases } from "../web/database.mjs";
import { usesInstruments, usesSoundBanks } from "../web/music.mjs";
import { countPictures, usedPictures } from "../web/pictures.mjs";
import { databaseText } from "./database.mjs";
import { bankText, synthText } from "./synth.mjs";
import { buildPage as dictionaryPage, readEntries } from "./dictionary.mjs";
import { buildPage as guidePage } from "./guide.mjs";

const args = process.argv.slice(2);
// STA-33: the one flag with a value, taken out before the others are read.
const iconAt = args.indexOf("--icon");
const icon = iconAt < 0 ? null : (args.splice(iconAt, 2)[1] ?? "");
const ide = args.includes("--ide");
const oneWindow = args.includes("--one-window");
const native = ide || args.includes("--native");
const allowShell = args.includes("--allow-shell");
const allPictures = args.includes("--all-pictures");
const flags = ["--all-pictures", "--ide", "--native", "--one-window", "--allow-shell"];
const [input, output] = ide ? [null, args.find((a) => !flags.includes(a))] : args.filter((a) => !flags.includes(a));
if ((!input && !ide) || (oneWindow && !ide) || (allowShell && (!native || ide)) || (icon !== null && (!native || ide || !/\.icns$/i.test(icon)))) {
  console.error("Usage: node tools/standalone.mjs [--native [--allow-shell] [--icon picture.icns]] <stack.xtstack.html> [out]\n       node tools/standalone.mjs --ide [--one-window] [out]");
  process.exit(2);
}
if (icon && process.platform !== "darwin") {
  console.error("--icon is for Mac apps only, so far.");
  process.exit(2);
}
let name, stem, html;
/** SBK-14: the page's instruments; a Mac app has the system's instead. */
function instruments() {
  return native && process.platform === "darwin" ? "" : synthText();
}

if (ide) {
  // The one-window build is an app of its own, so both can be installed.
  name = oneWindow ? "the IDE in one window" : "the IDE";
  stem = oneWindow ? "libreXTalk One Window" : "libreXTalk";
  html = await idePage({ XT_DICTIONARY_TEXT: dictionaryPage(readEntries()), XT_GUIDE_TEXT: guidePage(), XT_ICON_SETS: await iconSets(), XT_SYNTH_TEXT: await instruments(), XT_ONE_WINDOW: oneWindow });
} else {
  const bytes = await readFile(resolve(input));
  let text;
  try {
    text = new TextDecoder("utf-8", { fatal: true }).decode(bytes);
  } catch {
    console.error(`${input} isn't a text stack file. Open it in libreXTalk and save it as .xtstack.html first.`);
    process.exit(1);
  }
  name = basename(input);
  stem = name.replace(/(\.xtstack)?\.html$|\.(livecodescript|oxtscript)$/i, "");
  // PIC-2: only the icons, patterns, and cursors the stack uses.
  const pack = await readFile(at(PICTURES), "utf8");
  const pictures = allPictures ? pack : usedPictures(pack, text);
  console.log(`It carries ${countPictures(pictures)} of MetaCard's ${countPictures(pack)} pictures.`);
  // DB-6: SQLite too, if it opens databases. In an app the program has it.
  let database = "";
  if (!native && usesDatabases(text)) {
    database = (await databaseText()) ?? "";
    console.log(database ? "It carries SQLite, as it opens databases." : "It opens databases, but SQLite isn't built (tools/database.mjs), so they won't work.");
  }
  // SBK-14: the instruments too, if it plays any.
  const synth = usesInstruments(text) ? await instruments() : "";
  if (synth) console.log("It carries a small synthesizer, as it plays instruments.");
  // SBK-2: and the player for sound banks. In an app the program has it.
  let banks = "";
  if (!native && usesSoundBanks(text)) {
    banks = (await bankText()) ?? "";
    console.log(banks ? "It carries RustySynth, as it uses sound banks." : "It uses sound banks, but xt-synth isn't built (tools/synth.mjs), so its small synthesizer plays instead.");
  }
  html = await buildPage("web/player.html", { XT_STACK_NAME: name, XT_STACK_TEXT: text, XT_PICTURES: pictures, XT_DATABASE_TEXT: database, XT_SYNTH_TEXT: synth, XT_BANK_TEXT: banks });
  // SHL-2: the app runs shell commands for this stack's scripts, with no
  // asking; the mark must open the page, where a stack's text can't be.
  if (allowShell) html = "<!-- xt-allow-shell -->\n" + html;
}

if (!native) {
  const out = resolve(output ?? stem + ".html");
  await writeFile(out, html);
  console.log(`Wrote ${out} (${Math.round(html.length / 1024)} KB): ${name} as a standalone. Open it in a browser.`);
} else {
  const exe = process.platform === "win32" ? ".exe" : "";
  const program = at(`apps/xt-app/target/release/xt-app${exe}`);
  try {
    await readFile(program);
  } catch {
    console.error("Build the native app program first: cargo build --release --manifest-path apps/xt-app/Cargo.toml");
    process.exit(1);
  }
  if (process.platform === "darwin") {
    const out = resolve(output ?? stem + ".app");
    await macApp(out, program, html);
    console.log(`Wrote ${out}: ${name} as a Mac app. Open it with a double-click.`);
  } else {
    const out = resolve(output ?? stem + exe);
    // xt-app writes a copy of itself with the page appended (its format
    // lives in one place, apps/xt-app/src/payload.rs).
    const dir = await mkdtemp(join(tmpdir(), "xt-standalone-"));
    const page = join(dir, "stack.html");
    await writeFile(page, html);
    execFileSync(program, ["--fuse", page, out], { stdio: "inherit" });
    await rm(dir, { recursive: true, force: true });
    console.log(`Wrote ${out}: ${name} as a native app.`);
  }
}

/** A Mac app bundle: the program, the page in Resources, and Info.plist. */
async function macApp(out, program, html) {
  await rm(out, { recursive: true, force: true });
  await mkdir(join(out, "Contents", "MacOS"), { recursive: true });
  await mkdir(join(out, "Contents", "Resources"), { recursive: true });
  const exeName = stem.replace(/[^A-Za-z0-9 _.-]/g, "") || "Stack";
  await copyFile(program, join(out, "Contents", "MacOS", exeName));
  await writeFile(join(out, "Contents", "Resources", "stack.html"), html);
  // STA-33: the IDE's icon has the letters LXT; a standalone is its maker's
  // app, so it has its own, or the one without them.
  const picture = icon ? resolve(icon) : at(ide ? "web/icon/librextalk.icns" : "web/icon/librextalk-small.icns");
  await copyFile(picture, join(out, "Contents", "Resources", "icon.icns"));
  // The IDE has an id of its own; a standalone's comes from its name.
  const id = ide
    ? oneWindow
      ? "org.librextalk.ide.one-window"
      : "org.librextalk.ide"
    : `org.librextalk.standalone.${exeName.toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "") || "stack"}`;
  // The IDE carries libreXTalk's version (VER-1); macOS takes only its
  // numbers there ("26.0.0"), so a label such as "-beta.1" is left out. A
  // standalone is its maker's app, at 1.0 until it has a version of its own.
  const cargo = await readFile(new URL("../Cargo.toml", import.meta.url), "utf8");
  const numbers = ide ? (cargo.match(/^version = "(\d+\.\d+\.\d+)/m)?.[1] ?? "1.0") : "1.0";
  // Shown by the Finder's Get Info (maintainer's wording, 2026-12-27; also in
  // web/ide/about.xtstack.html). A standalone is its maker's, so has none.
  const copyright = ide ? "\n  <key>NSHumanReadableCopyright</key><string>© 2026 Paul McClernan and contributors</string>" : "";
  const plist = `<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>${escapeXml(stem)}</string>
  <key>CFBundleDisplayName</key><string>${escapeXml(stem)}</string>
  <key>CFBundleExecutable</key><string>${escapeXml(exeName)}</string>
  <key>CFBundleIconFile</key><string>icon</string>
  <key>CFBundleIdentifier</key><string>${id}</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleVersion</key><string>${ide ? numbers : "1"}</string>
  <key>CFBundleShortVersionString</key><string>${numbers}</string>${copyright}
  <key>NSHighResolutionCapable</key><true/>
  <key>NSMicrophoneUsageDescription</key><string>A stack wants to record sound.</string>
</dict>
</plist>
`;
  await writeFile(join(out, "Contents", "Info.plist"), plist);
  // STA-31: sign the finished bundle for no one in particular ("ad hoc",
  // which needs no Apple account). The linker signs only the Apple Silicon
  // program, not the page beside it, and macOS calls a downloaded app like
  // that damaged, with no way to open it anyway. Last, as the signature
  // covers the files above.
  execFileSync("codesign", ["--force", "--deep", "--sign", "-", out], { stdio: ["ignore", "ignore", "pipe"] });
}

function escapeXml(s) {
  return s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");
}
