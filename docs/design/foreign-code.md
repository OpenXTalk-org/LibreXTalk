# Foreign code: FFI, externals, and callbacks (design)

Status: **proposed, 2026-12-15.** Built so far: how calls travel (section 9), with SQLite as the first library.
Gathered from the maintainer's research notes (AI summaries, a 2005 Revolution mailing-list post on externals, and Rust sketches), kept where they fit libreXTalk's plans; their unchecked claims are marked.
Where foreign functions sit in the message path is already in `message-path.md` section 5.

## 1. What it is for

Scripts calling code outside the engine: C libraries, the system's APIs (Objective-C on macOS, Win32, POSIX, GTK), and later others.
The maintainer wants every kind of binding in time: `c:`, `objc:`, `builtin:`, and later `java:` (JNI) and more (2026-12-15).

## 2. Shape

- **One dispatcher, an adapter per binding kind.**
  A binding is parsed once, when its definition loads, then routed by its prefix: `builtin:` to the engine's own host calls (the `Host` trait), `c:` to a C adapter, `objc:` to an Objective-C adapter, later `java:`.
- **Declared from xTalk, in English-like words** (maintainer, 2026-12-15: "maximum English-like human readability"); see section 2a. LiveCode Builder's binding strings (`c:sqlite3>sqlite3_open`, `objc:Foundation>NSString.+stringWithUTF8String:`) are accepted only for compatibility, where imported code uses them.
- **Resolved once, called by number.** Loading checks the trust policy (section 5), finds the symbol, prepares the call (libffi's call interface), and caches it, so calls in `mouseMove` or `paint` handlers repeat no work.
- **Load at once, fail clearly.** Revolution's externals bound only at the next launch, which was their users' main pain (Alex Tweedly, use-livecode, 2005-06-22); here a library loads when asked, and a missing library or symbol is an error naming it that `try` can catch.
- **"Not on this system" is an ordinary error.** The web build answers `objc:` and OS-only `c:` bindings with it; a few common libraries may get JavaScript stand-ins later.
- **What loaded is listable**, as Revolution's `the externalCommands` and `the externalFunctions` were, for scripts and the IDE.

## 2a. How bindings read (maintainer, 2026-12-15)

Decided: bindings read as English as far as possible, in the tradition of Visual Basic's and Xojo's `Declare ... Lib` and AppleScriptObjC's `NSString's stringWithString:`, not LiveCode Builder's terse binding strings, Python's ctypes, or Ruby's `attach_function`.
A sketch, to be settled when built:

```
declare function sqliteVersion from library "sqlite3" named "sqlite3_libversion" returns text

declare command showAlert from library "user32" named "MessageBoxW" ¬
   with tWindow as a handle, tText as wide text, tTitle as wide text, tFlags as an integer ¬
   returns an integer

record Point
   x as a number
   y as a number
end record

put a new Point into tPoint
put 10 into the x of tPoint

use framework "Foundation"
put NSString's stringWithUTF8String:"hi" into tString
```

- **A block per library** (maintainer, 2026-12-15), for wrapping many functions without repeating the library on every line, after ToolBook OpenScript's `linkDLL ... end linkDLL` (a block declaring one DLL's functions), but with libreXTalk's English type names:

  ```
  foreign library "sqlite3"
     function sqliteVersion named "sqlite3_libversion" returns text
     function openDatabase named "sqlite3_open" with tPath as text, tDB as a handle to a database returns an integer
  end foreign library
  ```

  Not a bare `library ... end library`: in OpenXTalk and LiveCode a library stack is a stack of shared handlers put in the message path with `start using`, which gets `libraryStack` and `releaseStack` (LIB-7), and the same word for foreign code would confuse readers.
- **Library stacks deliver bindings.** Generated bindings, and hand-written ones, are library stacks holding `foreign library` blocks; `start using stack "Foundation"` loads them (the stack gets `libraryStack` as usual), and the stack's handlers can wrap the raw calls in friendlier commands.
- **Common needs as ready-made libraries**, so most people never write a binding: a database library (SQLite first) with readable commands (`open database`, `query`), as LiveCode's revDB and, by the notes, Gain Momentum's built-in database access did.
- Records are declared like `part ... end part` and used with `the x of tPoint`; pointers are engine-owned handles (`a handle to a Point`); raw memory is read with the binary chunks (`bytes 1 to 4 of tBuffer`).
- **C declarations as an option** (maintainer, 2026-12-15): for someone wrapping a new API who can't work out the English form, a C prototype may be passed as text to a function, the way `do ... as javascript` passes JavaScript, for example `declare from C "int strlen(const char *s);"`. It keeps one language: the C is data in a string, not a second syntax.
- **Generated bindings**, so few have to be written by hand: a tool reads what the systems already publish (macOS BridgeSupport files and the Objective-C runtime, GObject Introspection for GTK, Windows' Win32 metadata) and writes library stacks of the English declarations, so `start using "Foundation"` gives a script the API. macOS first, as the maintainer works there.
- **Bit and nibble chunks** (maintainer, 2026-12-16): `bit 3 of byte 2 of tBuffer` and `nibble 1 of byte 5 of tBuffer` (4 bits), read and set like other chunks, for flags and bit fields in raw memory and records; useful without FFI too, for binary file formats.
- Unions, function-pointer types and bit fields don't fit plain records; they get a few more record keywords, or come from generated bindings or the C option.

## 3. Values at the boundary

- **No raw addresses in scripts.** Pointers and system objects (an `NSObject`, an `HWND`, a `sqlite3*`) become **handles the engine owns** (foreign objects), with the release function to call when they are no longer used; one wrong number must never crash the program.
- **The engine owns all memory it hands out or takes back.** Results come back through the engine (a callback or an engine buffer), never as memory the library allocated for the engine to free: across C runtimes, on Windows especially, that crashes.
- **Strings live for the call:** converted strings (UTF-8, UTF-16 for Win32's `W` functions) are kept until the call returns, then freed.
- **C structures** are described to libffi, which handles their layout on each architecture.
- **Typed to text:** LCB's types (`Real`, `String`, `List`, `Array`, `Pointer`) need conversion rules to and from xTalk's text-first values.

## 4. Callbacks into the engine

Old externals could call back into the engine: send a message, evaluate an expression, get and set globals and variables (HyperCard's XCMDs, MetaCard's `getXtable` externals; facts from the maintainer's notes, unchecked against the original kits).
libreXTalk keeps that, under the callback standard (`docs/claude/08-decisions-and-roadmap.md`, item 33):

- **Never in the middle of a handler.** A callback from foreign code, possibly on another thread, is queued and delivered as a message through the standard callback form, in order, one at a time; the VM's own frames make that possible.
- **One queue for deferred effects:** foreign callbacks, process output (STR-8), and later LCB widgets' requests (redraw, post a message, run a script) all go through it.
- **C function pointers** the system calls (as `sqlite3_exec` or `EnumWindows` take) are made with libffi closures that only queue.

## 5. Trust

A stack from someone else must not get native code by opening (a `c:libc>system` call on `openStack`).
Native bindings are checked against a policy when they load, one of:
- **Strict**: only `builtin:`; the default for stacks from elsewhere and the web build.
- **Allowlist**: named libraries and frameworks only.
- **Trusted**: everything, after the person agrees.

This is the native-code half of the audit's S-1 (`docs/audits/README.md`), and is to be decided with it, as one trust model.

## 6. Where it lives, and platform details

- **Its own crate, `xt-ffi`**, used by `xt` and the native app, never by `xt-core` or the web build: FFI needs `unsafe` Rust and third-party crates (`libffi`, `libloading`; permissive licenses).
- **macOS:** load the framework, then `objc_getClass`, `sel_registerName`, and `objc_msgSend` through libffi; an instance method's receiver is the call's first argument, so only `_cmd` is added for it (a sketch in the notes added `self` twice); on Intel, floating-point and large-structure returns need `objc_msgSend_fpret` and `objc_msgSend_stret`; each script event or paint that calls Objective-C runs inside an autorelease pool, or objects pile up.
- **Windows:** 64-bit only, so the `@bytes` stdcall suffix of 32-bit Windows isn't needed.
- **Old externals:** not loaded as binaries (MetaCard and Revolution `getXtable` libraries are mostly 32-bit, for systems that are gone); our own small C interface keeps their good parts: one entry point returning a table of handlers, commands and functions, a pass flag and an error flag, callbacks into the engine.

## 7. Clean room

- Never read or copy LiveCode's or OpenXTalk's GPL glue code or headers (`external.h`, `XCmdGlue.h`, `libexternal`) or engine source; our header and tables are written from documents we may read, listed in `CLEANROOM.md`.
- Reimplementing an interface for compatibility is well supported in law, by fair use (Google v. Oracle assumed interfaces can be copyrighted), not because interfaces are free; it doesn't change what we do.

## 8. Questions for the maintainer

1. An exception to the no-`unsafe` rule for `xt-ffi`.
2. The trust model (S-1 with section 5).
3. The English declaration syntax in detail (section 2a is a sketch); LCB's binding strings for compatibility only (decided).
4. Whether foreign functions come before natives (`message-path.md` 5).

## 9. What the database library settled (built 2026-12-26)

Maintainer, 2026-12-26: use SQLite as an experiment for broader FFI bindings.
The code is `crates/xt-core/src/foreign.rs`, `Host::call_foreign`, and `crates/xt-database`.

- **FGN-1: a foreign call is a request to the host, never a direct call.** In the native app the engine is WebAssembly, and C code can only run in the app around it; so the script waits for an answer that may come at once (`xt`) or later (the app). `xt-ffi` must be a host-side library for the same reason.
- **FGN-2: numbers, never addresses.** What a library opens stays on its side in `Handles`; a number is never used again, so a stale or wrong one is an ordinary error. This is section 3's "handles the engine owns", with the host as the owner.
- **FGN-3: only values cross.** Where OpenXTalk passes variables by name, the engine looks them up first. Out-parameters (`sqlite3**`) will need the answer to carry several values.
- **FGN-4: values as text between programs:** a letter for the type and base64. Records, lists, and numbers with a C type need more letters.
- **Our names and synonyms** are registered together from one table, which the web engine has without the library itself.
- **Trust:** a library declares that it needs files, and the engine checks before the host hears of it. SQL shows why permission is by what a library *can* do, not by the arguments given.

Not tried yet, since the `rusqlite` crate makes the C calls: declaring a C function from xTalk (section 2a), libffi, and callbacks (section 4).
A library outside the engine can also be a WebAssembly module of its own in a page (DB-6): the page answers the same calls, in the same wire form, with the same Rust code; what differs is files, which must be fetched before the call and kept after it.
**The next experiment:** when `xt-ffi` exists, declare SQLite in a `foreign library` block and run the same tests (`crates/xt-database/tests/database.rs`) against it.
Also open: a page that reloads in the native app leaves its databases open until the app quits; handles should belong to a page.
A music player (SBK-12) is the first thing FFI should be able to replace: a library that wraps FluidSynth, say, would offer the same calls as the built-in players (load, start, stop, place, length, rate, wait for the end).
The rule for every such extra (maintainer, 2026-12-27): a small contract, players or drivers as modules behind it, and a plain fallback when there is none.
