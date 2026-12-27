// database.mjs: SQLite for web pages (DB-6) as the script xt-database.js,
// which a page loads when a stack opens a database (web/database.mjs).
//
//   cargo build -p xt-database-web --profile wasm-release --target wasm32-unknown-unknown
//
// That builds SQLite's C code, so it needs a C compiler that makes
// WebAssembly. Linux's clang does; Apple's doesn't, so on macOS:
//   brew install llvm
//   export CC_wasm32_unknown_unknown=$(brew --prefix llvm)/bin/clang
//   export AR_wasm32_unknown_unknown=$(brew --prefix llvm)/bin/llvm-ar

import { readFile } from "node:fs/promises";
import { gzipSync } from "node:zlib";
import { at } from "./bundler.mjs";

/** The module's bytes, or null if it hasn't been built. */
export async function databaseBytes() {
  return readFile(at("target/wasm32-unknown-unknown/wasm-release/xt_database_web.wasm")).catch(() => null);
}

/** The module as text, gzipped and in base64, or null. */
export async function databaseText() {
  const bytes = await databaseBytes();
  return bytes && gzipSync(bytes, { level: 9 }).toString("base64");
}

/** xt-database.js, or null. */
export async function databaseScript() {
  const text = await databaseText();
  return text && `// SQLite for libreXTalk's web pages (public domain, https://sqlite.org).\nglobalThis.xtDatabaseText = "${text}";\n`;
}
