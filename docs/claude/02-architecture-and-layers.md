## 5. Architecture

### 5.1 Layers (Decided)

| Layer | What it holds | Can it be dropped? |
|---|---|---|
| **Engine** | lexer, parser, bytecode compiler, VM with its own frame stack, values, chunk expressions, native primitives. No I/O. | No |
| **Object model** | stacks, backgrounds, cards, groups, controls; properties; scripts; message path | Yes (headless scripting without objects) |
| **Host interface** | the single door to the outside world: messages, dialogs, sleep, shell permission, and (planned) system information | Swappable per application |
| **xTalk Standard Library** | handlers in xTalk source and native Rust modules, seen as one layer | Yes, or replace it |
| **Extensions** | native (C ABI), WASM, or xTalk packages | Yes |
| **Toolkit backends** | realize parts on screen, produce events | Yes (headless is a backend) |
| **Importers and packager** | HyperCard stack import, 68K XCMD emulation, fused-executable builder | Yes |

### 5.2 Reducibility principles (Decided)

- Something is **native only when it must be**: it needs the OS, it needs speed, or it is a primitive the library is built from. Everything else is xTalk.
- Each layer is a Cargo feature or crate. A "bare core" build must compile with no objects, no shell, no standard library, and no GUI.
- Layers talk through narrow traits and data, never through each other's internals.
- Anything that touches the outside world goes through the `Host` trait. The engine must stay testable with a recording host.

### 5.3 The xTalk Standard Library layer (Decided; first step built 2026-11-28)

The maintainer's description, in summary:

- Some common but non-core syntax (`the systemVersion`, `the systemAppearance`, `the screenRect`, `the processor`) belongs in an **xTalk Standard Library**, not in the core.
- It sits in the **message path just before the engine**.
- It works in the spirit of Dan Gelder's HyperCard Simulator "SimScript": the language is extended with **xTalk handlers**. (We could not find documentation for SimScript. Work from this description and ask the maintainer to link or paste details.)
- A handler in this library is **callable as if it were part of the core language**. A `function sysAppearance` can be used as `the sysAppearance`, as in `if the sysAppearance is "blue gray" then ...`, so it reads like English.
- The library is **immutable but overridable**: scripts cannot edit it at run time, but any handler defined earlier in the message path (an object, a stack, a user library) overrides it by name.
- It may hold **non-essential parts of the core syntax** (things that need not be native).
- It may contain **native Rust modules next to xTalk source modules**, behind the same layer. Scripts cannot tell the difference. Speed-critical things such as `length` stay native.
- It provides **much of the basic syntax and the platform-specific features** beyond the core language, and it **creates the standard part set from `part ... end part` definitions at startup** (5.10).
- It can declare **protected** names that scripts may not override (5.7). The set of reserved names therefore depends on which library modules are loaded.

**Message path (target order)**

```
object -> groups -> card -> background -> stack
   -> user libraries (loose handlers; later "start using")
   -> xTalk Standard Library
   -> engine (native primitives)
```

Today's code puts loose `on` handlers at the engine level and keeps built-ins in the engine. Moving to the target order is the next big refactor (section 10).

**Built (2026-11-28), step 1 (LIB-1 to LIB-5):**

- **LIB-1** The library is xTalk source in `crates/xt-core/src/stdlib/*.xt`, compiled into the engine with `include_str!` (`stdlib.rs`, `MODULES`).
  `Interpreter::new()` loads it; `Interpreter::bare()` leaves it out and still runs the core language.
  `Interpreter::library_handlers()` lists its handlers; `:library` at the `xt` prompt prints them.
- **LIB-2** Message path: object, groups, card, background, stack, then the handlers a script loaded, then the library, then the native built-ins.
  A script's or object's handler of the same name wins.
  The library has its own table, which `load` and `set the script` never touch, so it is immutable.
  Library handlers run with no `me`, and their errors carry no line number (the lines belong to the library).
- **LIB-3** `the NAME` with nothing after it calls a function handler `NAME` (message path, then library), so `function sysAppearance` reads as `the sysAppearance`. Before, it was a syntax error. `the NAME of X` is unchanged (built-in function or object property).
- **LIB-4** `hostInfo(key)` is callable only from a library handler; anywhere else it is an error.
  It asks `Host::host_info(key)` (default: unknown, so empty).
  Keys so far: `appearance` (`light`/`dark`) and `systemVersion`.
  The `xt` host asks macOS (`defaults read -g AppleInterfaceStyle`, `sw_vers -productVersion`) or `uname -r`; the web host is told by the page (`xt_host_info`, `XtEngine.setHostInfo`), which reports the browser's light or dark setting and its changes.
- **LIB-5** First modules: `system.xt` (`systemAppearance`, its synonym `sysAppearance`, `systemVersion`) and `menus.xt`, a default `on doMenu` that carries out HyperCard's Go-menu items (`Next`, `Prev`/`Previous`, `First`, `Last`, each also with `Card`, and `New Card`) and passes everything else (MNU-14).
- **Built (2026-11-28): getProp and setProp handlers (PRP-5 to PRP-7)**, as remembered from LiveCode's documentation (check against OXT's).
  `getProp name` and `setProp name newValue` are handler forms next to `on` and `function`, filed under their own keys (`getprop name`), so a `function size` and a `getProp size` can share a name.
  **PRP-5:** reading a *custom* property (`the score of button 1`) sends `getProp score` along the object's message path; the handler's `return` value is the property, and if it passes the message (or no handler takes it) the stored value is read.
  **PRP-6:**
  `set the score of button 1 to v` sends `setProp score v`; the value is stored only if the handler passes the message or no handler takes it, so a handler can check, change, or refuse a value.
  Built-in and computed properties (`name`, `rect`, `mode`, the kind's prototype properties) never go to handlers.
  While a property's own handler runs for an object, reading or setting that property of that object goes straight to the stored value, so the handler can use it without calling itself.
  `me` is the object holding the handler, and `the target` is the object whose property it is.
  **PRP-7:** with no object, `set the NAME to v` sends `setProp NAME v` from the current object (or card) along the path to loaded handlers and the standard library, and `the NAME`, when no function `NAME` exists, asks a `getProp NAME` handler; this is how the library can offer settable global properties.
  **PRP-11 (2026-12-10, from OXT-Beyond's setProp entry):** keyed property handlers: `the mySet[key] of obj` and `set the mySet[key] of obj to v` go to getProp and setProp handlers for `mySet` (before only whole properties did); a header may name the key in brackets (`setProp mySet[pKey] pValue`, `getProp mySet[pKey]`; before, such a header was a syntax error, failing the whole script); a getProp gets the key as its first parameter in either form (LiveCode's plain `getProp mySet pKey` too); a bracketed setProp gets the key then the value, a plain one the value; passing reads or stores only that element.
  A bracketed setProp hears a set with no key too, with an empty key and then the value (2027-01-01, observed in OXT-Beyond; before, the value came as the key).
  **PRP-12 (2026-12-10):** while the lockMessages is true, getProp and setProp handlers don't run for custom properties, as OpenXTalk's dictionary says (the way scripts avoid recursion); a part definition's handlers for its own declared properties still run, since they are the property's behavior.
  **PRP-13 (2026-12-10):** so do a part definition's own getProp and setProp handlers (the SVG icon's `iconPath`): to a script they are the part's built-in properties, as a widget's are in OpenXTalk; the Tools palette sets its disclosure triangles' `iconPath` under `lock messages`.
  **PRP-14 (2026-12-23):** `the customKeys` lists, one a line and in name order, the custom properties a script made up: not those built into any kind of object, nor OpenXTalk's standard ones not yet built (WRN-2), nor those a part definition declares (PRT-3); `the customProperties` gives them as an array.
  Setting the customKeys keeps the listed ones and their values, adds new ones empty, and deletes the rest; setting the customProperties makes them exactly the array's; a built-in name is an error.
  Names come back lowercase, as the engine keeps them.
  **PRP-16 (2026-12-26, observed in OXT-Beyond 9.7.1):** custom property sets: a set is an array property the object's `customPropertySets` lists; `set the uSet["k"]` makes one, and the `customPropertySet` chosen is where custom properties, the customKeys, and the customProperties are looked for, until it is empty again; the choice isn't saved.
  An array put whole in a property is not a set, and is saved in OpenXTalk's format as one value; before, every array was saved as a set.
  Ours alone: such an array's elements can be read and set by key, and a set can be read whole, where OXT gives empty.
  Setting an unknown global property with no handler is still an error.
  Not yet: the array-key form (`getProp p[k]` / `the p[k] of x`).
  **PRP-15 (2026-12-26):** a property's name may be in a variable: `set the pProp of tObj to v`, `the pProp of tObj`, as in OXT-Beyond 9.7.1 (observed; before, this made a custom property called `pProp`). A property the engine or the object's kind has is always that property; an empty variable sets nothing.
- **Native standard-library functions (built 2026-11-29, LIB-6):**
  `Interpreter::register_native(name, fn)` adds a Rust function to the library layer: found after the message path, loaded handlers, and the library's xTalk handlers, before the built-ins, so a script's own handler still wins; it takes whole values and works as a function or as a command (setting `the result`); `native_functions()` lists them, and `:library` prints them.
  A module is a crate with a `register(&mut Interpreter)`; `xt` and the web engine call the ones they include, and a bare engine has none (reducibility).
  First module: `xt-compress`.
- Not yet: protected names and reserved errors (5.7); native Rust modules registered beside xTalk ones; moving built-ins and the `the` special forms into the library; a separate `librextalk-stdlib` crate; documentation metadata per handler; default items needing the host (Cut, Copy, Paste, Undo, Quit).

**`the NAME` resolution (target design).** The parser should produce a generic "the NAME [of X]" node and the VM resolves it at run time, so the parser needs no hard-coded list of names. Resolution order:

1. Core special forms: `the result`, `the itemDelimiter`, `the platform`, `the processor` (and later `the environment`), `the number of <chunk or object kind>`, chunk expressions.
2. An object property, when `of` names an object.
3. The message path, then the standard library: a `function NAME` or `getProp NAME` handler. `set the NAME to v` calls `setProp NAME`.
4. Native engine primitives.
5. A clear error.

A user handler defined lower in the path wins automatically. A build without the library still parses everything.

**Trust.**
Library handlers run with extra trust.
They may call a read-only host primitive (planned: `hostInfo(key)`, answered by the `Host` trait) that ordinary scripts cannot call.
This keeps system information out of the shell permission gate.
When no native answer exists, a library handler may fall back to `shell()` if the host allows it.

**Synonyms.** Names such as `systemAppearance` and `sysAppearance` are synonyms (an alias entry or a one-line handler). See the synonym rules in the Dialect Spec.

### 5.4 Current code layout (as built)

```
Cargo.toml                workspace
crates/xt-core/           the engine library, no third-party dependencies
  src/lib.rs              module list and re-exports
  src/lexer.rs            text -> tokens (Newline tokens, ';' acts as newline, '¬' continuation)
  src/ast.rs              syntax tree, including object specs and targets
  src/parser.rs           hand-written recursive descent parser, contextual words, backtracking
  src/compile.rs          syntax tree -> bytecode (Op), handlers, loop and try bookkeeping
  src/interp.rs           the VM, Host trait, values, constants, objects commands, dispatch
  src/chunk.rs            character/word/item/line spans, read, put, delete
  src/builtins.rs         built-in functions (math, text, time, params)
  src/shell.rs            shell() and background shell jobs
  src/objects.rs          World arena, ObjId, kinds, prototypes, properties, rects
  src/error.rs            XtError { message, line, col, incomplete }
  src/tests/              whole-script tests by topic, using the recording Capture host in tests.rs
crates/xt-stackfile/      stack file formats: PartNode tree <-> .xtstack.html (binary .xtstack planned)
crates/xt-compress/       compress and decompress (gzip), a native standard-library module (depends on miniz_oxide)
crates/xt-wasm/           the engine as a WebAssembly module (JSON interface, no imports) + js/xt.mjs glue and js/test.mjs
tools/wasi-run.mjs        runs wasm32-wasip1 test programs in Node.js (the runner in .cargo/config.toml)
tools/serve.mjs           a local web server (127.0.0.1 only) for trying the browser host page
tools/bundle.mjs          builds target/web/librextalk.html: the page, its JS, and the engine in ONE file that runs from disk
web/                      the browser host page: index.html, ui.mjs (dialogs), host.mjs, library.mjs, test.mjs
crates/xt-cli/            the `xt` program (rustyline REPL, `xt run file.xt`)
examples/                 hello, countdown, fizzbuzz, chunks, functions, sysinfo, objects (.xt)
```

**Planned crate layout (not yet done; rename to the `librextalk-*` family)**

```
librextalk-core      engine: lexer, parser, compiler, VM, values, chunks, error, Host trait
librextalk-objects   object model (feature)
librextalk-shell     shell access (feature, native only)
librextalk-stdlib    standard library: xTalk sources (include_str!) + native modules + loader
librextalk-cli       binary `xt`
librextalk-backend-* toolkit backends (headless, drawn, native)
librextalk-ext       extension manifest, loader, C ABI
librextalk-pack      fused-executable packager
librextalk-macfiles / -hcimport / -xcmd68k   legacy import (later)
```

Assumed naming (maintainer has not objected): crates `librextalk-*`, binary `xt`, script extension `.xt`.

### 5.5 How the VM works (as built)

- Scripts compile to flat **bytecode** per handler. Expressions use a value stack. Control flow is jumps. Loop counters use hidden variables whose names start with `#`, which the lexer can never produce.
- The VM keeps its **own stack of frames** (handler, program counter, locals, value stack, try entries, `me`, `target`, pending shell job).
  It does not use the Rust call stack, so a script can pause anywhere, even inside a function called from an expression, and resume later.
  Runaway recursion is a script error at depth 1000, not a crash.
- `Interpreter::run` returns `Status::Finished`, `Status::Sleeping(duration)`, or `Status::Waiting`. The host decides how to wait. `run_to_end` loops and calls `Host::sleep`. A GUI host should schedule a timer instead of blocking.
- **Host calls can finish later (HST-1 to HST-3).**
  `answer`, `ask`, the dialog forms, `save stack`, and `open stack` call host methods that return `Pending<T>`: `Ready(value)` now, or `Later`.
  On `Later` the op stays current and `run` returns `Status::Waiting`; the host calls `Interpreter::reply(HostReply::...)` (`Button`, `Text`, `Saved`, `Opened`) when it has the answer, then `run` again.
  Running again without a reply keeps waiting without asking twice; a wrong or second reply is refused; an `Err` given as a reply is a runtime error that `try` can catch.
  Works anywhere, including inside a function called from an expression.
  `run_to_end` cannot wait, so it reports an error if a host answers `Later`.
  This is what browser hosts need (5.18).
- `try`/`catch` unwinds across frames: the nearest open `try` anywhere on the frame stack catches a runtime error. `exit repeat` and `next repeat` close the try blocks opened inside their loop.
- Variables of loose statements persist between loads in `main_locals`, so the prompt remembers them. A runtime error keeps them.
- Errors carry line and column for syntax errors. Runtime errors carry a line only for handlers loaded from the source being run; handlers from object scripts carry none (their line numbers belong to the script text).
- `XtError.incomplete` is true when input ended inside a block, so the prompt can ask for more lines.
- Message dispatch: a command or function call starts at `me` (the object whose script is running) or, from loose statements, at the current card.
  It walks the path, then engine-level handlers, then built-in functions (including `shell`).
  `send` and the `go` lifecycle messages use the same finder.
  `pass` ends the handler and continues after the object that held it.

### 5.6 The Host trait (as built)

```rust
pub trait Host {
    fn message(&mut self, text: &str);                              // required: put with no target
    fn now(&mut self) -> Duration { /* the system clock; zero where there is none */ }
    fn environment(&self) -> String { "command line".to_string() }  // the environment
    fn sys_error(&self) -> i64 { 0 }                                // the sysError (SYS-1)
    fn sleep(&mut self, d: Duration) { thread::sleep(d) }           // default sleeps
    fn answer(&mut self, prompt: &str, buttons: &[String]) -> Pending<usize> { Pending::Ready(0) }
    fn ask(&mut self, prompt: &str, default: &str) -> Pending<Option<String>> { Pending::Ready(Some(default.to_string())) }
    fn choose(&mut self, request: &DialogRequest) -> Pending<Option<String>> { /* the default, or cancel */ }
    fn save_stack(&mut self, path: &str, stack: &PartNode) -> Pending<Result<(), XtError>> { /* can't */ }
    fn open_stack(&mut self, path: &str) -> Pending<Result<PartNode, XtError>> { /* can't */ }
    fn allow_shell(&mut self, shell: &str, script: &str) -> bool { false }  // deny by default
    fn warn(&mut self, warning: &Warning) {}                       // WRN-1: ignored by default
}
```

**Shell commands in the native app (built 2026-12-13, SHL-1, SHL-2).**
SHL-1: `Host::run_shell(shell, command)` lets a host run `shell()` itself, answering later with "status, a line break, the output"; the default `None` means the engine runs it.
The web engine sends `{"kind": "shell", "command"}`, and the page asks the native app, which runs it with the system shell on another thread; SHL-3 (2026-12-13): `do ... as <shell>` goes the same way, with the shell's name, its output in `it`; `open process` still needs an engine that starts processes.
SHL-2: the app runs them only while they are allowed: the IDE's File > Allow Shell Commands asks in the system's own dialog (`rfd`), which no script can answer, and keeps the choice in the app's settings folder; a standalone built with `--allow-shell` starts with them on, marked by a comment that must open the page, where a stack's text can't be.
The web engine's `allow_shell` follows the page's `allowShell` host info, and the app checks again.

**Warnings (built 2026-12-02, WRN-1).**
`Host::warn(&Warning)` hears about things that are probably mistakes but not errors, so the script goes on: so far, reading a chunk that does not exist (CHK-15).
A `Warning` has the message, the handler (empty for loose statements), and the line within that handler's own script, counted from 1.
The default does nothing, so behavior matches other xTalks; warnings never touch `the result`.
`xt run --warnings` and `:warnings` at the prompt print them to standard error; the WebAssembly answer carries a `warnings` list, which `xt.mjs` gives to a `warn` handler or `console.warn`.

**Unbuilt standard properties (WRN-2, field note FN-5, maintainer 2026-12-14, built 2026-12-16).**
Setting a property on an object still makes a custom property when libreXTalk doesn't have it, as LiveCode does for unknown names.
If the name is a standard OpenXTalk property that libreXTalk hasn't built, the host also gets a warning (WRN-1), once per name per session: the list is `crates/xt-core/src/unbuilt-properties.txt`, made from OXT-Beyond's `the propertyNames` (observed 2026-12-16), keeping the names that become custom on every kind.
A test fails when a listed property gets built, so the list stays true; custom properties with other names stay silent.

**Two handlers with the same name (built 2026-12-03, HND-20).**
When a script or a `part` definition has more than one handler of the same kind and name (ignoring case), the first one is used, as observed in OpenXTalk Beyond, and the host gets a warning with the unused handler's name and line.
(Until later that day the last one was used.)
Loading source again, as at the prompt, still replaces a handler.
Scripts are compiled where there may be no host (`load`, `set_property`), so these warnings are kept and handed over at the start or end of the next `run`.

**Each kind of handler has its own names (maintainer, 2026-12-03, HND-21).**
Commands, functions, `getProp` handlers, and `setProp` handlers are kept apart, as observed in OpenXTalk Beyond (`tools/oxt-handlers.livecodescript`): one script can have all four with one name, a command call finds only commands and a function call only functions along the whole message path, and `pass` goes on to the next handler of the same kind.
Calling one as the other is an error that says which kind exists.

**Private handlers (enforced 2026-12-03, HND-19).**
Only calls from the same script (an object's script, one `part` definition, or the loaded source) find a `private` handler, also through `do` and `value`.
Everything else skips it and goes on along the message path: other objects' calls, `send`, `dispatch`, and the engine's messages, as observed in OpenXTalk Beyond (`tools/oxt-private.livecodescript`, `tools/oxt-private-2.livecodescript`).
One difference: `pass` in a private handler doesn't compile there; here it goes on to the next public handler.

**Locals outside handlers, everywhere (built 2026-12-03, VAR-5, VAR-6).**
Besides objects' scripts (VAR-2), a `part` definition may hold `local` and `constant` declarations: its handlers share the locals, and each instance has its own values, as observed for behaviors in OpenXTalk Beyond.
In loaded source, such as a script file or the prompt, a `local` outside the handlers is shared with that source's handlers; other variables of the loose statements stay their own.

Planned additions: `hostInfo(key)` for system information, screen and display queries, clipboard, file dialogs, and the toolkit events interface.

**Sockets and host events (built 2026-11-29, SCK-1, SCK-2).**
`open socket [to] "host:port" [with message m]`, `write <data> to socket s [with message m]`, `read from socket s [until <text> | for <n> [chars|bytes]] [with message m]`, `close socket s` (a port number stops listening), `accept connections on port p with message m`, `the openSockets`, and `the socketTimeoutInterval` (default 10000 ms), with the messages `socketClosed`, `socketError`, and `socketTimeout`; forms and names as remembered from LiveCode's documentation (check against OXT's).
Each command is a word only in its own form (`read from socket`, `write ... to socket`, `accept connections`), so handlers with those names still work.
All go through one host call, `Host::socket(SocketCall)` (a `SocketRequest`, the owner object's reference, and the callback message), behind the Network capability (level 6); the default has no sockets.
Socket data is binary data, as in LiveCode; text is sent one byte a character when it fits, else UTF-8.
A read without a message waits (the script's `it`; a timeout is an error `try` catches, plus `socketTimeout`).
**Host events (SCK-2), new:**
`Host::poll_events()` hands the engine `HostEvent`s (object, message, arguments) that happened on their own: data for a `read ... with message`, a new connection, a closed socket.
The run loop files them with the messages sent `in` some time, due at once, so they run only when nothing else does; `Host::expects_events()` keeps a run idle instead of finished while a read or accept waits, so `xt run server.xt` keeps serving.
`xt` has real TCP (`crates/xt-sockets`, `std::net` and a reader thread per connection); the web page has none (browsers offer no TCP; WebSockets would be a different command).
SCK-3 (2027-01-01): secure sockets, `open secure socket` and `secure socket s`, with `without verification`, `with verification [for host h]`, and `using certificate c and key k`; `the sslCertificates` adds to what the system trusts.
  The encryption is `crates/xt-tls` (rustls with aws-lc-rs, trust from the system through `rustls-platform-verifier`), a small crate that only turns bytes into bytes, so its tests need no network; `xt`'s `secure` feature leaves it out, and then a script is told there is none.
  rustls marks its `ring` backend deprecated (no post-quantum key exchange), so aws-lc-rs is used.
SCK-4 (2027-01-01): a socket that can't open or be made secure is no longer an error: `the result` says why and its owner gets `socketError`, as OpenXTalk's dictionary has it; ours still waits for the connection (up to 10 s), where OpenXTalk connects in the background.
SCK-5 (2027-01-01): `hostAddress(s)`, `peerAddress(s)`, `hostNameToAddress(name [, message])`, `hostAddressToName(address)`; a name or address not found is empty with the reason in `the result`.
SCK-6 (2027-01-01): datagrams (UDP), `open datagram socket [from ":port"]` and `accept datagram connections`, whose message has the sender and the contents; `accept` puts the port in `it`, a free one for port 0.
SCK-7 (2027-01-01): `accept secure connections on port p with message m using certificate c and key k`, our own form from words the language has, as OpenXTalk documents none; the message comes once the connection is secure.
SCK-8 (2027-01-01): sockets in the native app, as in `xt`: both use `crates/xt-sockets`, and in the app it runs on a thread of its own (`Background`), which sleeps until a command or data comes.
  The engine in the page writes a command as one line (`SocketCall::to_wire`), the page passes it on, and events come back as `xtNative.socket`; a new engine closes the last one's sockets.
  A read without a message holds up the app's other socket commands until it is done, as it does in `xt`.
  Closing a listening port frees it at once (it stayed taken before).
  Each connection has a number besides its name, so late news of a closed one doesn't close another opened to the same address at once (it did before).
To do later, if a stack needs to be a server of other kinds (maintainer, 2027-01-01): SFTP, which runs over SSH, not TLS, and needs its own library; asking those who connect for a certificate.
New syntax only where it is really needed (maintainer, 2027-01-01).
Not yet: `the defaultNetworkInterface`, `return ... for value`.
Example: `examples/sockets.xt`, a server and a client in one script.

**The system's error number (SYS-1, maintainer 2026-12-18):** `the sysError` and `sysError()`, as MetaCard and OpenXTalk have it, give `Host::sys_error()`: the operating system's error number from the host's last file request (`errno` on Unix, `GetLastError` on Windows), 0 when it worked.
  `xt` keeps it for reading and writing `file:` urls, `the files`/`the folders`, `create folder` and `delete file`/`folder`; not yet for processes and sockets.
  A web page has no system to ask: it stays 0.
  Check `the result` first, as OpenXTalk's dictionary advises: the number means a failure only when the result isn't empty.

**Renaming and facts about the system (SYS-2 to SYS-9, 2026-12-25; dictionary and observation of OXT-Beyond 9.7.1, macOS):**
  SYS-2: `rename [file|folder|directory] <path> to <new path>`, a command only when `to` follows the path, through `Host::rename_path`, with the permission of `delete file` for both paths; a failure leaves "can't rename file" in `the result` and warns why.
  As observed in OXT, a file at the new path is written over without asking, the word for the kind is ignored, a folder takes the place of an empty folder but not of a full one, and an empty path fails; on Windows an existing file makes it fail (from OXT's dictionary, not observed), so `xt` checks first there, since Rust's rename would write over it.
  The page's store does the same (`library.renamePath`), moving what the browser's storage keeps; a rename between the disk and the page's store fails.
  SYS-3: the other words ask one method, `Host::system_fact(SystemFact)`, which may answer later; the default is empty.
  `the <word>` is always the system's, `<word>()` finds a script's own function first, and `the <word> of <object>` is still that object's property.
  The code is `crates/xt-cli/src/system.rs`, which the native app uses too; the page passes a `systemFact` request on to the app, and in a browser everything but `the tempName` is empty, since a browser tells a page nothing of the computer.
  SYS-4: `the tempName`. SYS-5: `the diskSpace`, of the `defaultFolder`'s disk, from `df` (the same number as OXT) or PowerShell. SYS-6: `the volumes`, `the drives`, from `mount` on macOS, which lists the system's own hidden volumes as OXT does (named for their folders, so one differs: `xarts` for OXT's `xART`), `/proc/mounts` on Linux, and drive letters on Windows (both guesses, not observed).
  SYS-7: `the machine` (macOS `hw.model`, as OXT; `uname -m`; Windows `PROCESSOR_ARCHITECTURE`, a guess) and `the hostName` (the `hostname` program, as OXT gives here; no network lookup, though OXT's dictionary speaks of one).
  SYS-8: `the processID` and `the openProcessIDs` (0 for one that has ended); `the openProcesses` is now in the order opened, as OXT has both.
  Not yet: a process opened for write leaving the list by itself when it ends, as OXT's dictionary says.
  SYS-9: `the commandName` and `the commandArguments`, `commandArguments(n)`: in `xt run file words`, the words after the file but for `xt`'s own options.
**Environment variables (ENV-1 to ENV-3, maintainer, 2026-12-27: "the way they do with Community Engine"; observed in OXT-Beyond 9.7.1 with a variable of our own):**
  ENV-1: `$NAME` reads one, any case, empty if not set; the host gives them all once, when a script first runs (`Host::env_vars`), and they are among `the globalNames`.
  ENV-2: they are global variables in every handler with no declaration; a change goes to every program started after it (`Host::set_env_vars`, `shell::set_environment`), empty stays set, and `delete variable` unsets. The engine keeps the changes itself and never changes its own process's environment, which isn't safe while threads run.
  ENV-3: `$0`, `$1`, ... are the command line's words, never given to other programs.
  ENV-4 (maintainer, 2026-12-27): in the Mac app, `$PATH` has Homebrew's (Apple Silicon, then Intel) and MacPorts' folders added at the end, where they exist, as the Finder gives an app only the system's; `xt` keeps the shell's.
  ENV-5, ENV-6 (maintainer, 2026-12-27; from OpenXION's dictionary): `applicationPath(name)`, short `appPath`, and `the applicationPaths`; ours looks in `$PATH` first, where OpenXION has a fixed list. `programPath` and `progPath` are left out (maintainer), and the document and file ones until something needs them. `appPath()` is the running program and `appPath("")` empty. `the appPath of` needs a quoted name, so a stack's own property still works.
  ENV-7 (maintainer, 2026-12-27): when no folder has the program, the last resort is the person's own login shell, `command -v` or `which` (csh), and `where` on Windows (`fact_or_shell` in `system.rs`).
  Only where shell commands are allowed, as it runs the shell's setup files; not when a script set the `applicationPaths`; three seconds at most; and only the path of a real program is taken from it, never an alias.
  Before that, a command built into the shell `shell()` uses (`/bin/sh`, asked without setup files; a list for cmd) answers with its own name, as `command -v` does (maintainer, 2026-12-27).
  In the native app the page gets all of them only where shell commands are allowed at the start; else a short list without secrets (`environment` in `apps/xt-app/src/app.rs`).

### 5.7 Strict and lenient modes (Open, design in progress)

**Paused (maintainer, 2026-11-29): keep today's behavior until the maintainer has discussed it with the community.** A design draft is in pull request #71 (`docs/design/strict-lenient.md`, not merged).

The maintainer has not decided whether there are two modes. The thinking so far:

- **Lenient** works the way HyperCard did and avoids errors wherever it can: an unassigned variable evaluates to its own name, a missing property is empty, an out-of-range chunk is empty, and so on. Stack authors may **override some built-in syntax** with their own handlers.
- **Strict** raises errors for those cases.
  **Chunks are settled without a mode** (maintainer, 2026-12-02): an out-of-range chunk reads as empty in every mode and the host gets a warning (`Host::warn`, WRN-1), so a script behaves as in other xTalks and an author can still find the mistake.
  Warnings may serve other candidates below the same way.
- In **both** modes, a script may never override the **core language**, nor the standard-library names that the library marks as **protected** (special cases).
  A conflict is reported as a **reserved error**, and it should be reported when the script is loaded or compiled (when it defines a handler, variable, part, or property with a reserved name), not when it runs.
- Three tiers of names: **core** (fixed), **protected standard-library** names (declared by library modules, so "dynamically reserved"), and **ordinary standard-library** names (overridable, at least in lenient mode).

Open points: where the mode lives (engine flag, stack property, script pragma, per extension), the default, whether imported legacy stacks run lenient, and the full list of mode-dependent behaviors.
Candidates: unassigned variable, out-of-range chunk, missing property, boolean strictness, arithmetic on non-numbers, deleting a nonexistent chunk, shadowing a library name.

Suggested implementation: one `Mode` value read by the VM and the loader, with every mode-dependent behavior behind it, so the question stays cheap to change.

**Lenient reading of slips (built 2026-11-29, TOL-1 to TOL-10).** Real stacks hold slips that their scripts' authors got away with, so the parser reads them when `Parser::lenient` is on. It is always on for now; it is the one switch a strict mode would turn off, and nothing else changes with it:
- **TOL-1:** doubled `the the` and `of of`.
- **TOL-2:** `the short name the owner of me` and `the short id image "x"`, with the `of` left out.
- **TOL-3:** `put x to y` for `into`.
- **TOL-4:** `the field "Name"`, a `the` before an object named by text, a number, or `id`.
- **TOL-5:** `answer info` for `information`.
- **TOL-6:** `the intersect(a, b)`, a `the` before a function call.
- **TOL-7:** `there is a tObj`, a variable holding a reference.
- **TOL-8:** `dropShadow[color] of btn 1`, a keyed property without `the`.
- **TOL-9:** `unlock screen with push right`, with no `visual effect`. An effect given as quoted text or worked out at run time that libreXTalk doesn't know (QuickTime's `"reveal right"`, `the visualEffect of me`) plays as `plain`; an unknown bare word stays an error (VFX-1).
- **TOL-10:** `go to card "cd" & tName`, the name joined on without parentheses.
- **TOL-11 (2026-12-02):** `if tList not empty`, the `is` left out. Also TOL-2 for `set` (`set the scroll fld "Log" to 0`) and TOL-7 for an element (`there is not a sServers[tPort]`).
- **TOL-12 (2026-12-03):** a `*/` alone on its line outside any handler is ignored; inside one it is an error (maintainer).
- **TOL-13 (2027-01-02):** empty as the condition of `if`, `while`, or `until`, or beside `and`, `or`, and `not`, counts as false, as a global no script has set (`if tRunning then`, from the maintainer's drum grid stack); the host gets a warning. Observed the same in OXT-Beyond, 2027-01-02, which takes any text but `true` as false; here other text, such as `if "maybe"`, is still an error, as it is most likely a slip.

Plain gaps fixed at the same time, in every mode:
- **LEX-10:** a `\` continuation followed by a comment.
- **OBJ-24:** `show button 1 at 10,20`.
- **CTL-17:** `repeat for each item i in a, b, c`.
- **CHK-14:** `codepoint` chunks, the same as `char`.
- **VFX-5:** `open iris`, the direction first.

Import survey: 398 failing scripts to 333.

### 5.8 Reserved words (direction changed)

The earlier decision was "no reserved words, contextual parsing".
The new direction, in the Smalltalk tradition, is a **small to medium set of reserved words in the core**.
The code still has none: it decides from context with backtracking (`word` and `line` are still ordinary variables).
Plan: reserve a small structural set in strict mode, keep contextual reading of non-core words in lenient mode, and let the standard library add dynamically reserved names.
A reserved-name conflict is an error at load time.

A **proposal only** (for discussion) for the core set: structure `on`, `function`, `getProp`, `setProp`, `end`, `part`; flow `if`, `then`, `else`, `repeat`, `exit`, `next`, `pass`, `return`; data `put`, `get`, `set`, `global`, `local`; errors `try`, `catch`, `throw`; special words `me`, `the`, `it`; word operators `and`, `or`, `not`, `is`, `contains`, `div`, `mod`.
Commands such as `add`, `delete`, `answer`, `ask`, `create`, `go`, `show`, `hide`, and `wait` would become standard-library features if syntax extension (5.9) can express them.

### 5.9 Syntax extension (Open, the central design question)

If most commands, functions, and properties come from the standard library, authors need a way to declare **grammar** (for example `add 5 to x`, or `answer "Sure?" with "Yes" or "No"`) in xTalk itself, with no side-car language. LiveCode Builder's `syntax` definitions are the model to learn from.

Sketch for discussion, not decided:

```
syntax command "add" <value: expression> "to" <target: container>
  calls addTo(value, target)
end syntax
```

A declaration maps a pattern of literal words and typed slots to a handler call. It is compiled into the parser's tables when the library loads. It is scoped to the layer that declares it. A dialect profile (5.12) is a bundle of such declarations, aliases, and library modules.

**`speak` uses the platform's own text to speech** (maintainer, 2026-12-26; built 2026-12-26, TTS-1 to TTS-4), as the library `speech` outside the engine (FGN-1): the crate `xt-speech` in `xt` and the native app, `web/speech.mjs` in a page.
  TTS-1: one speech at a time, in the background, through `say` (macOS), the .NET speech classes in PowerShell (Windows), `spd-say` or else `espeak-ng` (Linux, FreeBSD), or the browser's `speechSynthesis`; with none, `the result` says so.
  On Linux Speech Dispatcher comes first because it speaks with whatever voice the person set up (maintainer: eSpeak is poor): Piper and RHVoice both work through it, so neither is bundled or known by name.
  The native app's page speaks itself where its web view can, and asks the app where it can't.
  TTS-2: voices by name; an unknown one is the system's own; genders come from the system on Windows and through Apple's APIs, elsewhere from a short list of known names.
  TTS-3: speed 1 to 300 words a minute, pitch 30 to 127, volume 0 to 100, each turned into the system's own scale; they count from the next `speak`.
  TTS-4: HyperCard's `with voice <name>` and `with male|female voice` are for that text only.
  TTS-5 (2026-12-26): on macOS, `AVSpeechSynthesizer` (10.14 and later) speaks, else `NSSpeechSynthesizer`, else `say`, chosen while the program runs; the older one also speaks below 119 words a minute, which the newest doesn't go down to.
  Observed on macOS 15: in a program with no event loop an `AVSpeechSynthesizer` speaks only its first text, so each text gets a new one; on macOS 26 an `NSSpeechSynthesizer` says for a moment that it isn't speaking while it is, so the end counts after a tenth of a second; `xt run` waits for the end of the speech, which stops with the program.
**Fallback backends** (maintainer, 2026-12-26): a feature of the system tries the newest API first, then older ones, then a command-line tool, such as `arecord` for recording sound on Linux; the C Speech Manager is left out, as `NSSpeechSynthesizer` is on every macOS we run on.
**`unsafe`** (maintainer, 2026-12-26) is allowed in small modules that talk to the operating system, never in the engine, each use with a `SAFETY` comment saying why it is right; the first is `crates/xt-speech/src/apple.rs`.
  Tried for real only on macOS; Windows and Linux are tested as far as the commands they run.

**Motivating example: `speak` (`XTStdLibrary_mac.xt`).**
The maintainer wrote this handler to show that "natural language" syntax can already be added with plain xTalk and a shell call, with no engine change.
It is a demonstration, not a finished library module.
Today it relies on space-style calls: in `speak "Hello" with "Alex" to file "~/hi.aiff"` the words `with`, `to`, and `file` arrive as ordinary parameters, and the handler checks them by position (`if pWith is "with" ...`), then runs macOS `say` through `do ... as bash`.
That shows what a declaration must improve on:

- Keywords use up parameter slots, so each optional phrase shifts the parameters after it.
- A misspelled keyword (`speak it wth "Alex"`) is not an error; it silently takes another branch.
- Arguments must be single tokens or parenthesized (`speak (line 2 of x)`).
- Nothing marks a slot's type (text, container, file path) or the platform the command needs (`the platform` is `macOS`).

The declared form would let the parser match the keywords and hand the handler only the values:

```
syntax command "speak" <text: expression> ["with" <voice: expression>] ["to" "file" <path: expression>]
  calls speak(text, voice, path)
end syntax
```

Questions: the pattern language; optional phrases (as in `speak`); precedence and ambiguity rules; error messages that name the pattern; by-reference targets such as containers and chunks; whether ordinary scripts or only libraries may declare syntax; interaction with reserved words and protected names.

**Forms to consider when this is designed (maintainer, 2026-12-10; not decided):**
- **`to get <functionName>` (SenseTalk, ToolBook OpenScript):** a function handler declared with `to get`, as SenseTalk's `to handle` and ToolBook's `to get` and `to handle` declare handlers; `to get` read as `function`, `to handle` as `on`.
  A library's new function could be written this way beside `function`.
- **Possessive `my` (AppleScript):** `my name`, `my rect`, `get my foo` as `the name of me`; AppleScript uses `my` for the script's own properties and handlers.
  A declared property or function could then be named possessively without `the ... of me`.
- **Apostrophe possessives (Dan Gelder's SerfTalk betas, as the maintainer recalls them):** `button 1's name` for `the name of button 1`.
  Probably not (maintainer, 2026-12-10): possessives would come from `my` and `of`, not `'s`. An apostrophe outside quotes stays an error ("Unexpected character").

