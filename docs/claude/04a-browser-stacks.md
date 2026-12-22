## 5. Architecture (continued)

### 5.18 Stacks that run in a browser (direction decided, not built)

A `.xtstack.html` file should work as a self-contained, offline, interactive web page.

- **Engine:** the core compiled to WebAssembly (not asm.js, which is obsolete). Needs the `no_std` core (B3) with shell, threads, and `std::time` left out.
- **Why it fits:** the VM never blocks. `Status::Sleeping` becomes a `setTimeout` that resumes `run`, so `wait` does not freeze the page.
- **`xt-wasm` crate:** a few exported functions (load a stack, send a message, run until paused, get and set properties) plus a small hand-written JS glue file. Avoid `wasm-bindgen` unless the API grows.
- **Browser host (JS):** `put` writes to a message box element; `answer` and `ask` are in-page dialogs, which needs a "waiting for the person" run status (open question 10); `answer file` uses a file input, `ask file` a download; shell is always denied; `the platform` is `HTML5`.
- **HTML5 backend:** `xt-` custom elements become live widgets; DOM events become messages (`mouseUp`), and property changes update the elements. This is a toolkit backend (roadmap D) aimed at the DOM.
- **Runtime placement, chosen when saving:**
  *embedded* (the WASM as base64 in the file; works offline from one file; adds the runtime's size to every stack; identical bytes every save, so no diff churn) or *linked* (`<script src="xt-runtime.js">` beside the stack; tiny).
  Proposed default: linked; `with runtime` embeds.
  The embedded runtime carries a version so a newer engine can offer to update it.
  Script source stays the truth; the page compiles scripts when it loads (5.11).
- **Main target (Decided, 2026-11-27):**
  WebAssembly/JS/HTML5 is a main build target for fused standalone apps and for the IDE, and browsers are a main test platform.
  The HTML5 backend may use standard DOM elements and HTML5 APIs (canvas, SVG, media, storage) for rendering and implementation, and works around sandbox and permission limits where it must.
- **Presentation roles in the browser:**
  "native" widgets are DOM elements (button to `<button>`, field to `<textarea>` or a contenteditable block, scrollbar to `<input type="range">`, image to `<img>` or `<canvas>`, graphic to SVG or canvas, card to a positioned container, stack to the page or a window-like container); "drawn" parts render on a `<canvas>`.
  Same object model and messages either way (R2).
- **Everything in the browser is asynchronous**, so the VM must be able to pause on any host call, not only `wait`: a new run status meaning "waiting for the host" (open question 10) comes first. The VM's own frame stack already makes this possible.
- **Sandbox and permissions, and the planned workaround for each** (to verify per browser):
  - `answer file`: `<input type="file">` needs a user gesture, so the browser host shows an in-page "Choose file" button while the script waits; the file's contents come in through the host, not by path.
  - `ask file` and `save stack`: the File System Access API where it exists (Chromium), otherwise a download; stacks may also be kept in the browser's private storage (OPFS or IndexedDB).
  - `answer color`: `<input type="color">`. `answer record` and recording: `getUserMedia` plus `MediaRecorder`, which need a permission prompt and a secure context (check whether `file://` counts in each browser).
  - `url`: `fetch`, limited by CORS; a page opened from `file://` cannot read other local files.
  - Shell access: never available. `the platform` is `HTML5`.
  - The engine's permission layer maps onto browser permissions instead of replacing them.
- **Testing in browsers:** the engine's conformance tests also run as WebAssembly (in Node.js for speed), and end-to-end page tests run in a real browser.
  **Built (2026-11-28):**
  `tools/cdp.mjs` drives headless Chrome through the Chrome DevTools Protocol with only Node's built-in WebSocket client (no dependencies): launch, open a page, evaluate, wait for a condition, and real mouse and keyboard input (move, press, release, drag, insert text).
  `web/browser.test.mjs` opens the single-file page from `file://` with a per-test script (`#autorun`) and really clicks: card buttons, typing into fields, menubar menus and their items, option menus, dragging a window, the close button's `closeStackRequest`, minimize and the taskbar, and answering a dialog.
  CI runs it on Linux with `REQUIRE_CHROME=1`; locally it is skipped when no Chrome is found (`CHROME` sets the path).
  Firefox and WebKit (for example with Playwright) are still open.
- **Built (2026-11-28): `xt-wasm`.**
  The engine compiles to a WebAssembly module (`cargo build -p xt-wasm --profile wasm-release --target wasm32-unknown-unknown`, about 407 KB, 155 KB compressed) that imports nothing and uses no `unsafe`.
  JS writes text into a buffer the engine hands out (`xt_input`), calls an export (`xt_load`, `xt_run(now_ms)`, `xt_reply_button`, `xt_reply_text`, `xt_reply_cancel`, `xt_reply_saved`, `xt_reply_opened`, `xt_reply_failed`), and reads a JSON answer (`xt_output_ptr`, `xt_output_len`) with a `status` (`loaded`, `finished`, `sleeping` with `ms`, `waiting` with a `request`, `replied`, `error` with `message` and `line`) and the `messages` that `put` showed.
  The web host answers every dialog and file call `Later` with a request (`answer`, `ask`, `dialog`, `save` with the `.xtstack.html` text, `open`).
  `crates/xt-wasm/js/xt.mjs` wraps this as `XtEngine` with an async `runScript(source, handlers)` for browsers and Node.js.
  Tests: Rust tests of the same logic, `node --test crates/xt-wasm/js/test.mjs` against the real module, and the core, stack-file, and web-engine suites run as WebAssembly with `cargo test --target wasm32-wasip1` (Node.js via `tools/wasi-run.mjs`).
  CI runs all three in a `wasm` job.
- **The clock comes from the host (HST-4):**
  WebAssembly without an operating system has no clock, and reading it there stopped the engine.
  `Host::now` supplies the time for `the seconds`, `the ticks`, `the milliseconds`, and the random seed; the default reads the system clock, and the web host uses the page's `Date.now()` passed to `xt_run`.
  This also helps the `no_std` core (5.15).
- **The page's demo is a tour (2026-11-29):** an eight-card "Tour" stack (2026-12-03: Styled text, Music, and Motion cards, and links on the first card): visual effects between cards, a scripted `Counter` part with its properties as JSON, colors in every format with a light/dark switch, dialogs, dates, JavaScript, a timer, find, and HyperCard-style menus behind buttons, and a browser part and a player.
  2026-12-10: a Tables card, after Windows, linked from the first card: a dataSheet whose cells are edited in place (closeCell reports the change), `pick` from its first column, and a total of its third (TBL-1 to TBL-11, PCK-1); the Tour has 15 cards. Later the same day: a scrolling cheat sheet of the table syntax under the table (cells, rows, columns, pick, split and combine by column, the columnDel and rowDel, `sr`, closeCell), with As CSV (split and combine by column with a comma columnDelimiter, DLM-2) and Syntax buttons.
  2026-12-11: a Painting card, after Pictures, linked from the first card (maintainer: to show the new painting): a picture to paint in with the Brush, Spray, Oval, or Pencil, Draw Multiple and Draw Centered checkboxes, a Mirrors button that steps the image's brushMirrors from 0 to 8, Kaleidoscope (a script painting with `drag`), and Clear; the card stays in the browse tool and paints by script while the mouse is down (PNT-14); the Tour has 16 cards.
  **Prebuilt (maintainer, 2026-12-02):** the Tour is a stack file kept in the project, `web/tour.xtstack.html`, and is edited as one: its `Counter` definition and its handlers are the stack's own script, as in HyperCard and LiveCode, so it works the same in the page, saved, and as a standalone.
  (It used to be built by the editor's script with loose handlers, which `save stack` never writes, so standalones made from it had buttons that did nothing.)
  The page opens it on load (the single-file build carries it as `XT_TOUR_TEXT`; served from source, the page fetches it) and closes the engine's empty stack; **New engine** opens it again; the stack list shows it as "tour.xtstack.html (built in)".
  `#autorun` (browser tests) leaves it closed.
  The editor instead held a short script for trying the language (chunks, `constant`, `filter`, `sort`, arrays and JSON, a function, a question to the Tour, dates); since 2026-12-05 it is the Tour's last card, "Try the language", which puts it in the Message Box's Script tab (MSG-4), with its function in the card's script.
- **Built (2026-11-28): the browser host page (`web/`).**
  `node tools/serve.mjs`, then open `http://127.0.0.1:8000/web/`.
  A grab bar under the Screen panel resizes it by dragging, the arrow keys (Shift for bigger steps), or a double-click to go back; the height is kept in `localStorage`, and `the screenRect` follows (2026-12-02).
  A Console (the page's notes, errors, and warnings; `put` shows in the Message Box palette on the screen, MSG-3), and in-page dialogs on the HTML `<dialog>` element; lines are typed in the Message Box (its Script tab replaced the page's script editor, MSG-4, 2026-12-05).
  `host.mjs` maps each engine request to a "ui" object, so Node.js tests (`node --test web/test.mjs`) run it with the real engine and a fake page.
  Browser limits handled: no paths, so `answer file` opens the browser's file picker from a button in the dialog (it needs a click) and returns the file's name, which `open stack it` can then use; `ask file` and `answer folder` ask for a name; `save stack` keeps the stack in `localStorage` (or memory when storage is off) and the page lists saved stacks with Remove (File > Download Stack downloads the front one); `answer color` uses `<input type="color">`; `answer effect` offers a list of effect names (no previews until effects exist); `answer record` says recording isn't available yet and cancels.
  Classic Mac file types in `of type` map to extensions (`TEXT` to `.txt`, `STAK` to no filter).
  Not yet tested in a real browser by automation: the DOM dialogs were checked only by hand-reading; browser end-to-end tests (Playwright) are the next step.
  **The engine's state (WEB-2, maintainer 2026-12-05):** the bottom right corner of the Screen shows "libreXTalk", the build's label ("test build <commit>", from `XT_BUILD_LABEL`), and `running` once the page has loaded the engine (or `running a script`, or `running, waiting for the modal window to close`); it was "Finished." in the page's header before.
  A script's error leaves the engine running (the error is in the messages); `#status`'s `data-run` says how the last run ended (`finished`, `error`, `modal`), for tests.
  The page's own notes (fonts, standalones, New Engine) go to the messages.
  **A stopped engine (WEB-1, 2026-12-05):** a trap in the WebAssembly (a Rust panic, or running out of memory or stack) leaves the engine half changed, so `XtEngine` never calls it again: `stopped` holds why, `onStop` is called once, and later calls throw `EngineStopped`.
  `xt-wasm` keeps a panic's message and place through a panic hook (`xt_panic_ptr`, `xt_panic_len`), so the corner says, for example, `not running: index out of bounds (at crates/xt-core/src/interp.rs:120)`; without one, it gives the trap's own words.
  The screen then stops running timers and drawing; New Engine starts a fresh one.
- **Built (2026-11-28): a single-file page that runs without a server.**
  A page opened from `file://` may not fetch other files (so it can't load the `.wasm`), and Chrome refuses JS module imports from files; neither rule stops WebAssembly from running once it has the bytes.
  `node tools/bundle.mjs` writes `target/web/librextalk.html` with the engine as base64 (about 556 KB in all) and the modules inlined into the page's own module script; the page uses the embedded bytes when they are there and fetches the `.wasm` otherwise.
  The bundler refuses two modules declaring the same top-level name and any `</script` in inlined code.
  Checked: `node --test web/bundle.test.mjs` (no imports or external scripts left; the embedded engine runs a script), and headless Chrome loading the file from `file://` reaches "Ready." **No asm.js build for now (maintainer, 2026-11-28).**
  Every current browser runs WebAssembly.
  This is the base for embedding the runtime in `.xtstack.html` files.
- **Built (2026-11-28): the first HTML5 backend (`web/backend.mjs`).**
  The page shows the current card.
  The engine gives a **view** (`Interpreter::view`, BKD-3): the stack, the card, and the card's parts (the background's first, behind the card's), each with its `ref`, `kind`, `props`, and, for a group, `parts`; it never touches the DOM (R2).
  `describe(view)` turns that into element descriptions (Node.js tests), and `render` builds them: button as `<button>` (or a checkbox or radio button by `style`, `hilite` checking it), field as `<textarea>` (read-only with `lockText`), scrollbar as `<input type="range">`, image as `<img>` from `filename`, graphic as a CSS-drawn `<div>` (`rectangle`, `roundRect`, `oval`; `foreColor`, `backColor` as `#rrggbb`, names, or `r,g,b[,a]`), group as a container, all placed by `rect` and hidden by `visible`.
  Events: a click sends `mouseUp` through the message path (`Interpreter::send_event`, BKD-1; handlers can show dialogs and wait); typing sets a field's `text` (`Interpreter::set_property`, BKD-2); a checkbox's `autoHilite` toggles `hilite` first.
  Events run one at a time, and the card is redrawn after every run and event.
  The WebAssembly module exports `xt_send`, `xt_set_property`, and `xt_view`; `XtEngine` has `sendEvent`, `setProperty`, `view`.
  Checked in headless Chrome from `file://` (the `#autorun` address runs the page's `<script type="text/x-xtalk" id="xt-autorun">`, which only the browser tests add).
  Not yet: fonts beyond size and family, text styles, images from stack data, scrolling fields, `mouseWithin`, `enterInField`, `tabKey`, `arrowKey`, and keys outside fields, redrawing only what changed, and visual effects.
  **Built (2026-11-29), interaction (EVT-1 to EVT-3):**
  `Interpreter::send_event_with(ref, message, args)` sends an event with parameters, and `event_passed()` then tells the backend whether to do the default action: true when no handler took the message or it was passed off the end of the path (EVT-1).
  `set_pointer(x, y, down)` and `set_click(x, y)` give `the mouseLoc`, `the mouseH`, `the mouseV`, `the clickLoc`, `the clickH`, `the clickV`, and `the mouse` (`up`/`down`), card-relative (EVT-2).
  WebAssembly: `xt_send` takes `args`, `xt_event_passed`, `xt_pointer`; `XtEngine.sendEvent(ref, message, handlers, args)`, `eventPassed`, `setPointer`.
  The page sends `mouseDown` on a press, `mouseStillDown` every 100 ms while held (never overlapping), `mouseEnter`/`mouseLeave`, and for fields `openField` on focus, `closeField` or `exitField` on leaving (changed or not), and `keyDown` with the key and `returnInField` before typing: the key or new line is typed only if the event was passed, so handlers can refuse keys (EVT-3).
  The page now redraws only when the view changed, and a redraw keeps the focus and text cursor in the same field (open-field state is kept by reference, not on the element).
  Checked with real clicks and key presses in headless Chrome.
  **Built (2026-11-29), keys (KEY-1 to KEY-3):**
  Tab in a field sends `tabKey`; unless a handler takes it, focus moves to the next field on the card (Shift-Tab the previous), wrapping (KEY-1).
  Outside fields, the arrow keys send `arrowKey left|right|up|down`, Return `returnKey`, and a typed character `keyDown`, to the current card of the front window; not in a field, a dialog, or with Command or Control (menu shortcuts) (KEY-2).
  The standard library's `arrowKey` handler (`stdlib/keys.xt`) does HyperCard's default: left and right go to the previous and next card, wrapping; up and down are passed (KEY-3).
  **Built (2026-12-09), arrows in fields (KEY-5):** an arrow key in a field (without Shift, Option, Command, or Control) sends `arrowKey` to the field; the caret moves at once, as the browser moves it, and goes back where it was if a handler takes the message and leaves the text alone; the standard library passes `arrowKey` from a field, so the arrows never change cards while someone is typing.
  **Built (2026-12-16), more key messages (FN-4):** sent only to a field or card whose message path handles them (EVT-12), so a key with no handler keeps the browser's behavior.
  KEY-6: `rawKeyDown` with the key's code comes first: the character's number for a character key, else the X11 keysym LiveCode and OpenXTalk use (Escape 65307, F1 65470); if a handler takes it, nothing else happens for the key; in a field, keys the browser edits with (arrows, Backspace, Delete) can't be held back, so for them it is only a notice.
  KEY-7: letting go of a key sends `rawKeyUp` with its code, then `keyUp` with the character for a character key.
  KEY-8: Escape sends `escapeKey`; the keypad's Enter sends `enterKey` outside fields and `enterInField` in a field, where, passed, it types a new line as Return does.
  KEY-9: F1 to F15 send `functionKey` with the number; browsers and systems keep some for themselves.
**Typing can be undone (KEY-10, 2026-12-17):** the page puts a typed character in as the browser does (`insertAsTyped`), not by setting the field's whole text, so undo works; and a redraw in which only the typed text changed is skipped (`onlyTyped`), since a new element would have nothing to undo.
  **Built (2026-11-29), selection and find:**
  `select <chunk> [to n] of <field>`, `select text of`, `select before|after ...`, `select empty` (SEL-1); the engine keeps one selection (field and character range), set by `select`, `find`, and the backend (`Interpreter::set_selection`, WebAssembly `xt_selection`, `XtEngine.setSelection`); the view marks the selected field and a `selectionSeq` that rises with each selection a script makes, and the page shows each such selection once, converting between characters and UTF-16 units (SEL-2); `the selectedText`, `selectedChunk` (`char 5 to 7 of field 1`), `selectedLine`, `selectedField`, naming a field that is not the card's own by its id (SEL-3).
  `find [normal|string|chars|whole|word|words] <text> [in <field>]` searches every field of every card from the current one, wrapping once, ignoring case: plain `find` at word starts, `string` anywhere, `whole` whole words; a repeated find goes on after the last match; found: goes to the card (closeCard, openCard), selects the match, `the result` empty; else `not found` (FND-1); `the foundText`, `foundChunk`, `foundLine`, `foundField` (FND-2).
  Forms as HyperCard and LiveCode, as remembered; check against OXT's docs.
  **Built (2026-11-29), visual effects (VFX-1 to VFX-3), `effects.rs`:** effects `plain`, `dissolve`, `wipe|scroll|push left|right|up|down`, `barn door|iris|zoom open|close` (`zoom in|out`), speeds `very slow`, `slow`, `fast`, `very fast` (`slowly`, `quickly`), read into a plain form at parse time, an unknown one a syntax error (VFX-1); `visual [effect] ...` queues an effect for the next card change in the script (dropped when the script ends), `go ... with visual effect ...` sets it for that change (VFX-2); `unlock screen with visual effect ...` plays it on the current card; the view gives the backend `transition` and `transitionSeq`, and the page draws each once with the Web Animations API, laying a copy of the old card over the new one (VFX-3).
  `answer effect` offers the same names, and its choice works as is in `go ... with visual effect it`.
  **More effects (VFX-7, 2026-12-02):**
  LiveCode's `reveal left|right|up|down` (the old card slides away), HyperCard's `shrink to` and `stretch from` `top|center|bottom`, `venetian blinds` and `checkerboard` (drawn as a dissolve for now), and `cut` (plain).
  **Effects with no direction (VFX-8, 2026-12-03, from the maintainer's "Visually Effective" stack):**
  `shrink` and `stretch` alone are `shrink to top` and `stretch from top` (the place is Provisional: OpenXTalk's dictionary gives no default); `wipe`, `push`, and `reveal` go down and `scroll` left, as that dictionary says; `venetian blinds` and `checkerboard` are now drawn as such, the new card opening in strips or squares (`clipCells`).
  **Page curl and flip (VFX-9, 2026-12-03):**
  `curl left|right` (the maintainer's choice: like the pages of a book; `left` is the default), `curl up|down` and `flip left|right` (OpenXTalk's names, iOS only there).
  The curl is a fold crossing the page with the paper's back mirrored over it (`curlPage`).
  **Final images and queues (VFX-10, 2026-12-03):** an effect ends on the card or `to black|white|gray|inverse`; several queued before a card change play in order, divided by `; ` in the view's `transition`.
  **Effects stay in the window (VFX-12, 2026-12-09, maintainer):** while an effect plays the stack's window clips its cards (`overflow: clip` on the frame, restored after), so push, scroll, reveal, zoom, flip, and the curl never draw outside it; the title bar and menubar are above the cards.
  **Computed effects (VFX-11, 2026-12-03):**
  `visual effect tEffect [words]`, `"wipe" && tWay`, `it`: worked out when the script runs; unknown then is `plain` and a warning.
  A bare word is a variable only if the script uses it earlier, so typos stay syntax errors.
  Not yet: effects in native backends.
  **The screen is drawn while a script waits (VFX-6, 2026-12-02):** the page used to redraw only when a whole handler ended, so a handler that went to several cards with effects and waits between them (the Tour's "Show the visual effects") showed nothing for seconds and then only its last effect.
  Now the page draws before every sleep (`wait`, the steps of `move`), as HyperCard and LiveCode do, unless `lock screen` is on (the view gives `lockScreen`), so each effect starts at once.
  Effects never needed a prepared image: the page keeps the old card's elements and animates them over the new card.
  **Planned (maintainer's idea, 2026-12-02): card snapshots.**
  A small, compressed image of each card as last drawn, kept by the backend (not the engine), for a HyperCard-style "show cards" grid of miniatures, stack previews in the IDE, and preview icons saved into stack files (as some OXT forks do on macOS), perhaps cached in an engine-made folder.
  Not designed further yet.
- **Public test build (2026-11-28):**
  `.github/workflows/pages.yml` publishes to GitHub Pages, https://openxtalk-org.github.io/LibreXTalk/, on every push to `main` (and by hand from the Actions tab), but only when the browser tests pass.
  The site is the single-file page (`index.html`, labelled "test build <commit>"), the same file as `librextalk.html` for downloading and using offline, and `engine/xt_wasm.wasm` with `engine/xt.mjs` for embedding.
  The repository's Pages source is set to **GitHub Actions**, not "Deploy from a branch" (maintainer agreed, 2026-11-28): branch mode only offers the root or `/docs` and publishes committed files, but the site is build output (the bundled page and the `.wasm`), so it would mean committing a fresh ~557 KB build on every change and could go stale; `docs/` is also reserved for the exported spec documents (section 7).
  If the site ever 404s after a merge, check that the Pages workflow ran for that push (GitHub once skipped the push that merged #17 entirely).
- **Built (2026-11-29): web standalones (STA-1), the first step of R7.**
  `node tools/standalone.mjs Game.xtstack.html [Game.html]` writes ONE HTML file: the player page (`web/player.html`: the whole window is the screen, no editor or message box; `put` goes to the browser console, a script error shows in a banner), the engine, and the stack, which it opens at once, closing the engine's own empty stack; the page title follows the stack's label or name.
  It runs offline from disk or any web server.
  The runtime the test page and players share moved into `web/screen.mjs` (the `Screen` class: engine, event queue, card events, keys, screen size, theme), the screen's styles into `web/screen.css`, and the bundling into `tools/bundler.mjs` (`buildPage`, which also inlines stylesheets and writes `<` in embedded strings as `\u003c`).
  Input: `.xtstack.html` or a script-only stack.
  **In the page (STA-2, built 2026-11-29):** File > **Download as Standalone** (until 2026-12-05 a button in the stack list) downloads the front stack's saved file as `<name>.html`, built in the browser, offline: the single-file build carries the player as a template without its engine (`buildPage(..., { engine: false })`, placeholders `__XT_WASM__`, `__XT_STACK_NAME__`, `__XT_STACK_TEXT__`), and the page fills in its own engine and the stack (about 116 KB more for the template).
  A page served from source has no template and says how to build one.
  **Native apps (STA-3, built 2026-11-29; maintainer's choice: wrap the web standalone in the system's web view now, truly native UI kits later):**
  `apps/xt-app`, its own Cargo project (so the engine and `xt` don't take on its dependencies) with its own `deny.toml`, is one window holding the system's web view (`wry` 0.57.2 and `tao` 0.37.2, from the Tauri project: WKWebView on macOS, WebView2 on Windows, WebKitGTK on Linux) showing the single-file player page, so a stack runs as in a browser.
  `node tools/standalone.mjs --ide` builds the IDE the same way (STA-19).
  `node tools/standalone.mjs --native Game.xtstack.html` (after `cargo build --release --manifest-path apps/xt-app/Cargo.toml`) writes `Game.app` on macOS (the page in `Contents/Resources/stack.html`, keeping the program's signature whole) or one executable with the page appended on Windows and Linux (`xt-app --fuse page out`; the page, `XTPAGE01`, and its length as a little-endian u64, `payload.rs`); `xt-app page.html` opens a page directly.
  `--allow-shell` with `--native` lets the stack's scripts run shell commands without asking (SHL-2, 2026-12-13); the IDE starts with them off, and File > Allow Shell Commands turns them on.
  The page tells the window the stack's title and size through `window.ipc.postMessage` (`fit`, title, width, height), after moving the stack's drawn window to the corner, so the native window is just the stack's window.
  **Frameless (STA-4, built 2026-12-02):** in the app the player draws that stack with no frame of its own (`withoutNativeFrame` in `screen.mjs`, which empties its decorations in the drawn view only, never in the engine or a saved stack), so the real window manager's title bar and border are the only ones; the window is sized to the card plus any menubar.
  Other stacks the app opens are still drawn windows inside it.
  `XT_APP_DEBUG=1` prints what the page says.
  **License exception (maintainer, 2026-11-29):**
  `wry` requires five MPL-2.0 crates (`cssparser`, `cssparser-macros`, `selectors`, `dtoa-short`, `option-ext`), allowed by name for `xt-app` only (CLEANROOM.md).
  **Temporary (maintainer, 2026-11-29): to revisit later; the exception may be removed by replacing `wry` with thin per-platform wrappers on permissive crates (`objc2` for WKWebView, `webview2-com`, `webkit2gtk-rs`).**
  CI builds, tests, and packages it on all three systems and starts it on Linux under a virtual display.
  **Dialogs and files (STA-5, built 2026-12-03):**
  `answer file`, `answer files`, `ask file`, and `answer folder` show the system's dialogs (`rfd`) and give real paths; a full path (`/`, `~`, `C:/`) in `url "file:..."`, `open stack`, `save stack`, `files()`, and a player's filename is on the disk, and a plain name stays in the page's own store, as in a browser.
  Stacks are saved whole or not at all.
  **Menus (STA-6, built 2026-12-03):** the front stack's menubar, or else the app's own stack's, is the system's menu bar (`muda`): at the top of the screen on macOS, of the window on Linux; on Windows the page still draws it, because `muda` needs `unsafe` there.
  The menu bar's height is never measured: the page asks for what its content is missing.
  A Mac app also gets the standard app menu, and an Edit menu if the stack has none.
  **The bridge:**
  `web/native.mjs` and `apps/xt-app/src/app.rs`, JSON requests over `window.ipc.postMessage`, each with a key made when the app starts, so a web site in a browser part can't reach the disk.
  **The toolkit is replaceable (TLK-1, the maintainer's wish):** only `apps/xt-app/src/toolkit/` names the GUI crates; the rest uses the `Toolkit` and `Events` traits there.
  Not yet: downloads from inside the web view, icons, signing and notarizing.
  **One system window per stack (STA-11 to STA-19, decided 2026-12-11, design in `docs/design/native-windows.md`):** the baseline native deploy; one engine in the app's first web view draws each stack into its own system window opened with `window.open` (only `about:blank`, STA-13); the message path is unchanged; the front window is the topStack.
  Built 2026-12-11 for the player and the development page (`#drawSystemWindows` in `screen.mjs`; the player's own stack keeps the app's first window, the development page puts every stack in its own); not yet: Windows and Linux checks.
  **Window kinds, the backdrop, and the hidden engine window (STA-21, STA-22, BDR-3, built 2026-12-11, macOS):** the app makes each stack's window itself and sets its level from the page's `stackWindow` (palettes float and hide while the app is in the background, modal windows above them, the backdrop behind everything); a close box only asks; a standalone hides the engine's window and quits with its last stack; the development page keeps its window as the Console, without the stand-in screen.
  **The IDE in windows (STA-19, built 2026-12-11):** `node tools/standalone.mjs --ide` builds the development page as a native app (`libreXTalk.app`, `org.librextalk.ide`), every IDE stack in its own system window and the first window kept as the Console; it carries the dictionary's page (`XT_DICTIONARY_TEXT`, offered as `xtDictionaryPage()`), which `xtShowDictionary` shows as the browser part's `htmlText` when there is one (IDE-1).
  **The IDE in one window (STA-23, maintainer 2026-12-12):** `node tools/standalone.mjs --ide --one-window` builds a separate app, `libreXTalk One Window.app` (`org.librextalk.ide.one-window`), for people who prefer every stack in the IDE's one window, as the browser page shows them; the build sets `XT_ONE_WINDOW`, which turns off the page's `allInSystemWindows`.
  **No web view menu over a stack (STA-24, maintainer 2026-12-12):** `contextmenu` is cancelled in each stack's own window and over the page's stacks (`noWebMenu` in `screen.mjs`), so the web view's Reload and Inspect Element don't show there (Reload didn't bring a stack's window back, and in one window it started the page over); a right click is left for contextual menus from scripts, not built yet (the page passes only the main button to scripts today).
  **Live resizes (STA-16, maintainer's report 2026-12-12):** while the person resizes a stack's window (`inLiveResize`), the app holds where the page asks for that window and places it once they let go, looking every 50 ms (`release_held` in `children.rs`); placed at once, a stack that fits itself to its contents (the Tools palette) flickered between its size and the drag's.
  The Tour is not resizable (its cards are laid out for its size; maintainer, 2026-12-12); the Message Box (MSG-5) and the Dictionary (IDE-1) keep their controls to the window's edges with the geometry library as they are resized, and the Tools palette reflows its tools into as many columns as the width holds, then fits the window to them.
  The app measures a stack's window by its web view's bounds, not tao's inner size, which stays at the window's first size on macOS once wry puts its own view in the window's place (`moved` in `children.rs`); `XT_APP_DEBUG=1` logs what each move tells the page.
  The main window's frame sizes (`placed` in `window.rs`) still use tao's inner size, so they are wrong after a resize by hand in a single-window standalone on macOS: to fix.
  The Tools palette fits its window back to its tools after every resize, even one that keeps its columns, so the window's corner is at the palette's resize triangle, and takes no fewer columns than fit on the screen (maintainer, 2026-12-12).
  After the person moves or resizes a stack's own window, the page tells the app the stack's place again even if it is the one it told it last, as the window is no longer there (`#systemWindowMoved` in `screen.mjs`).
  WIN-16: a stack in a system window of its own has its frame as the engine's `frame.<ref>`: the app's title bar (`place.frame`) for the windows the app makes, the outer size past the inner one for a browser's, plus a menubar drawn in the window; before, its effective rect had no title bar, so the Tools palette kept asking to sit under the menu bar, where macOS wouldn't put it.
  The window back where it was before the app placed it is never taken for a step on the way: a stack that fits itself back while the person drags its left or top edge keeps its place, so "the new place with the old size" is where the person has it, and must be heard (maintainer's report, 2026-12-12).
  While the app places a window for the page, it ignores only the system's in-between states (the new place with the old size, or the old place with the new size), so a person dragging a window that resizes itself (the Tools palette) is still heard.
  A press in a stack's own window hears its release on that window (`pressedIn` in `backend.mjs`), not the engine page's; the app doesn't report its own moves on the way to a place it was given (`settling` in `children.rs`), as the system sizes a window a moment after moving it.
  On macOS the stacks' windows take the first click, and the app sets each one's `resizable` and size limits from the page (WIN-20); during a drag it ignores the page's late answers with places it already reported (`caught_up` in `children.rs`), and the page passes the engine only the latest move or resize waiting (maintainer, 2026-12-12).
  A system window's late focus no longer opens a stack that has closed (`focus_stack`, STA-15); text is measured in a hidden, laid-out card while the page's screen isn't shown (MSR-1, `#measuringBox`).
  **Modal windows and alerts (STA-17, STA-20, built 2026-12-11):** a modal stack's system window, or the window an `answer` or `ask` shows in, leaves every other stack's window inert until it closes, and brings itself back to the front when another comes forward; the development page's own tools stay usable, so a stuck dialog can be looked into.
  Without the system's alerts, the page's dialog shows in the front stack's window, not in the first window behind it (`PageUi.home`).
  On macOS (maintainer, 2026-12-11: "can we have native macOS windows for answer/ask dialogs?") `answer` and `ask` are the system's alerts (`NSAlert`, app-modal, `ask` with a text field; `apps/xt-app/src/toolkit/alerts.rs`); the first button is the default, as on the page; if the app can't show one, the page does.
  Checked by hand on macOS 2026-12-11 (a three-button `answer`, then `ask`).
- **The page's files are one virtual file store (2026-12-02):** files the person picked or dropped, files scripts wrote (`put ... into url`, `close file`, STR-1), and saved stacks are one namespace in `web/library.mjs`, so `url`, `open file`, and `open stack` all see the same files, as on a disk; a stack a script wrote opens like any other.
  Its file store has folders (VFS-1): `the defaultFolder` starts empty, the top, and `the files` lists the files there (FLD-2).
  **Planned (maintainer, 2026-12-02):** keep written files in the browser's own storage (OPFS or IndexedDB) so they outlive the page, as saved stacks do in `localStorage` now, and import stacks the same way.
- **Later: a JavaScript build for browsers without WebAssembly** (Deferred, maintainer 2026-11-28).
  Browsers on vintage operating systems that can't run current browser versions (WebAssembly arrived in the major browsers in 2017) have no WebAssembly.
  For them, convert the same module to plain JavaScript with a WebAssembly-to-JS converter such as `wasm2js` from Binaryen (Apache-2.0, a build tool only, never shipped), rather than maintaining a separate asm.js engine.
  Expect a larger and slower file.
  To check when it is built: the converter's output must run under the oldest browser targeted (very old engines may lack language features the output uses, such as `BigInt` for 64-bit integers, so the converter's options or a lowering step may be needed); the page then picks the JS build when `typeof WebAssembly === "undefined"`; and the JS glue (`xt.mjs`) and page code must also be written for those older engines (no modules, `async`, or `TextEncoder` there).
- **Order (revised):** the "waiting for the host" run status (done, 5.5); `xt-wasm` (done); the browser host page (done); the single-file page (done) with its JS glue, running the engine tests as WebAssembly; the browser host (message box, dialogs, stack storage); the HTML5 backend (DOM, then canvas for drawn parts); browser tests in CI; then embedding the runtime in `.xtstack.html`.
  The `no_std` core (B3) is still needed for the Wii, but not for the browser, because `wasm32-unknown-unknown` has a usable `std` (the core already builds for it).
- **Toolchain:** the maintainer uses rustup's stable toolchain (`~/.cargo/bin`, put ahead of Homebrew on PATH in `~/.zprofile`; Homebrew's `rust` stays installed because another formula needs it to build).
  The `wasm32-unknown-unknown` target is installed, and `cargo build -p xt-core --target wasm32-unknown-unknown` succeeds (2026-11-27).
  The Wii target (5.15) will need rustup's nightly plus `rust-src`.

**The page, updated (2026-12-04):**
The Tour has two new cards: Pictures (SVG and the built-in icons) and Editing (the pointer tool, clone and group, and geometry).
**Paths (2026-12-05, maintainer's request):** a Tour card with a curved graphic made from an SVG path and a polygon made from points, both with handles to drag (editMode); its buttons read the `SVGPath`, the `points`, and the `effective SVGPath` (points as a path), and turn the polygon into a path; the shapes are set again on each `openCard`.
The Script area remembered the last 50 scripts run (`web/history.mjs`, removed 2026-12-05 with the Script area itself: its place is the Message Box's Script tab, MSG-4).

**A menu bar group by its name (MNU-35, 2026-12-17, from MetaCard's IDE):** `set the defaultMenubar to "<name>"` names a group of the current stack, else of another stack in memory; a name no group has is an error.

**The page's menu bar (MNU-16, maintainer, 2026-12-05):** `the defaultMenubar`, as in LiveCode, is a group of menu buttons shown when the front window has no menubar of its own.
The page draws it in a bar along the top of the stand-in screen, inside the Screen section, above the windows (`renderMenubar` in `backend.mjs`; maintainer, 2026-12-05), as a desktop's menu bar; a native app shows it as the system's menu bar when the front stack has none (`systemMenus` in `native.mjs`).
The page's own menus come from a hidden stack, `web/menubar.xtstack.html` ("Menubar", opened before the Tour): File (Open Stack..., Download Stack, Download as Standalone), Edit (Undo, Redo), and Tools (Tools Palette, Message Box, Browse, Edit), Help (Dictionary).
**The Dictionary window (IDE-1, maintainer, 2026-12-09):** Help > Dictionary calls `xtShowDictionary` (`stdlib/ide.xt`), which makes an ordinary resizable stack, "Dictionary", with a browser part filling its card (kept so by the geometry library through `xtStick`) showing `dictionary.html`, the dictionary's page beside the IDE's own (the native IDE carries the page and shows it as `htmlText`, STA-19): the published site has it there, `tools/bundle.mjs` writes it beside its file, and `tools/serve.mjs` makes it from the entries at `/web/dictionary.html`.
It is made once and opened again and brought forward after that; as an IDE stack its title bar stays below the top of the working screen (WIN-22).
**The IDE's folders (IDE-2, maintainer, 2026-12-09):** `xtFolder("preferences")` and `xtFolder("support")` (`stdlib/ide.xt`) are the system's folders of those kinds with `libreXTalk` inside, made the first time; the page answers `specialFolderPath` with `/preferences` and `/support` and keeps files written under them in the browser's storage (`web/library.mjs`), so they last between visits; they are the home of the planned Home stack (`docs/design/home-stack.md`).
**The Console (IDE-3, maintainer, 2026-12-12):** in the native IDE where every stack has a window of its own, the IDE page's own window, the Console with the engine's warnings and errors, is hidden once the Tour is open; Tools > Console (`xtShowConsole`, which calls the page's `xtShowConsole()`) shows it and brings it to the front; its close box hides it instead of quitting (the app's `engineWindow` message with `closeHides`), and Quit still ends the program; in a web page and in the one-window build it is part of the page and stays in view.
**Unsaved stacks before the IDE ends (IDE-4, maintainer, 2026-12-12):** the engine keeps each mainstack's tree from when it was opened, saved, made, or handed over (`import_stack`; the engine's first stack too), and `the xtChanged of stack` (read-only, libreXTalk's own name, decided 2026-12-12) is true when the tree it would save now differs, leaving out its window's place and the card shown; `changedStacks()` in `xt.mjs` lists those mainstacks at once, without running a script.
**Zipped IDE builds (STA-25, maintainer, 2026-12-12):** `test-release.yml` builds the IDE with `tools/standalone.mjs --ide` (and `--one-window` on macOS) on each system and adds the zips to the test pre-release on main; macOS zips are made with `ditto`, which keeps the bundle whole.
**The Property Inspector (IDE-5, maintainer, 2026-12-12: first of the IDE's tools, before a Script Editor and an object browser):** Tools > Inspector, `xtShowInspector` in `ide.xt`; a palette with a table field (TBL-9) of the selected objects' properties from `the xtPropertyInfo` (name as written, type, settable or readonly); several objects show only the properties all have, `(mixed)` where values differ; an edited value is set on each, through `do`; it subscribes to `selection,properties` (PUB-1) and `ide.xt` hears `closeCell` for it. Next: editors by type (color, boolean, choices), with MetaCard's palettes as a reference (port allowed).
  The warning is the IDE's, not the engine's, and optional (maintainer, 2026-12-12): File > Warn About Unsaved Stacks, checked while on, on at first, kept in the page's storage (`xtWarnAboutUnsaved`).
  The page (`index.html`) leaves out the IDE's own stacks (Tour, Tools, Menubar, Message Box, Dictionary); closing or reloading a web page, or the one window, asks the browser's own question (`beforeunload`); in the native app, Quit is the app's own menu item (not the system's, which ends at once) and the engine window's close box asks too: the app tells the page (`quitAsked`), which holds the quit (`quitHeld`) and runs `xtConfirmQuit`, an alert naming the stacks with Cancel and Quit, or quits at once with none; a page that doesn't hold the quit within a second can't keep the program from ending.
  Not covered: Quit from the Dock and logging out, which end the program without asking.
  **Downloads (STA-10, maintainer, 2026-12-05):** the File menu's Download items replace the stack list's Download and Standalone buttons: they take the topStack's `filename` and call the page's `xtDownloadStack(name, standalone)` with `do ... as javascript`, which downloads the file as saved, or the standalone made of it; a stack never saved gets an answer saying to save it first.
They replace the page's "Open a stack file" and "Tools" buttons; the saved stacks stay listed under the Console.
**The Script Editor (IDE-6, maintainer, 2026-12-16; step 1 built 2026-12-17):** `edit [the] script of <object>` calls `xtEditScript` (`ide.xt`) with the object's long id, or with a value holding a reference; Tools > Script Editor opens the selected object's script, or the card's.
One window with a tab for each open script (tabs are the default, maintainer; a window for each script will be a preference).
Apply compiles; an error shows with its line selected, and the object keeps its old script.
Closing a tab or the window asks when changes weren't applied; the window's question is in the editor stack's own `closeStackRequest`, since one in the library would be in every stack's message path.
`edit` leaves the defaultStack as it was, so the asking script goes on with its own stack.
What comes next (colors, completion, snippets, window mode): `docs/design/script-editor.md`.
**The font and size of scripts (IDE-7, maintainer, 2026-12-17):** the global `the scriptTextFont` (Menlo) and `the scriptTextSize` (12), HyperCard's names, decide how scripts look wherever they are edited: the Script Editor and the Message Box.
A stack's own `scriptTextFont` and `scriptTextSize`, when not empty, come first (our addition).
Setting either calls the library's `xtScriptTextChanged`, so every open field that shows a script follows (2026-12-17: any field whose `xtColorScript` is true, in any open stack, and My Snippets; and the colored layer gets the field's line height in pixels, since WebKit may set a textarea's "normal" one apart from the layer's); `xtKeepScriptText` keeps the global ones in the page's storage for later sessions, and nothing else does, so an imported stack can't change them for good.
**The colors of scripts (IDE-8, maintainer, 2026-12-17: wherever scripts are edited, in light and dark, with sets people can add):** a field whose `xtColorScript` is true is drawn in the colors of `the xtScriptColors`, the global set or its stack's own; the Script Editor and the Message Box use it.
  Selected text is see-through in `color` as well as in its fill color (2026-12-19): Firefox 162 draws selected text in `color`, so it showed twice, under its colors.
`script_colors.rs` says what each word is, with the engine's own lexer (`lex_line`), and never fails on a script half typed; the view carries the colors for the stack's look, and the page asks `script_words` again as the person types.
Only the drawing changes: the field stays a plain textarea with see-through text, and a layer over it draws the colors (`scriptLayer` in `backend.mjs`), so undo, the caret, and what is applied are untouched.
A set is plain text (`kind, light, dark`); the standard one is `crates/xt-core/src/script-colors.txt`, its colors at least 4.5 to 1 against the field in both looks (tested).
Colors only, no bold or italic, which could move the colored text off the field's own.
A person's sets are files in `Script Colors` in the support folder; the one in use is kept with its text in the page's storage (`xtKept`), so starting reads no file.
In the page, `files()` of a folder under `/preferences` or `/support` now lists that folder's own files.
**Completion and snippets (IDE-9, maintainer, 2026-12-17: as the Pulsar editor's autocomplete):** a field with `xtColorScript` and an `xtCompleteFor` (the kind of object the script is for) offers words and snippets by the caret after two letters.
**Windows and handlers (IDE-10, IDE-11, maintainer, 2026-12-16):** each editor window is an editor of its own ("Script Editor", "Script Editor 2", ...), and the handlers in `ide.xt` work on the one in use (`xtEditor()`).
  The View menu (which took in Colors) gives each script a window in place of a tab, moving what was typed, and shows or hides the list of handlers; both are kept for the next session.
  The list follows the script's own `textChanged` and `selectionChanged` (KEY-11), which every field now sends, only when a script hears them.
  IDE-18 (maintainer, 2026-12-19): the list shows `part Knob` as a line with the part's own handlers indented under it, apart from the script's; completions in other scripts don't offer them. The engine already kept each part's handlers as a scope of their own: HND-20's warning is only for two in the same one.
  While the person types, `drawnBeside` in `backend.mjs` draws only the other parts that changed, so the field keeps its element and its undo.
**The maintainer's palettes (IDE-20, maintainer, 2026-12-22):** Align & Distribute, the Text palette, and the Window Manager are the maintainer's own stacks, made in OXT-Beyond and checked 2026-12-22 for anything from a GPL IDE (none: their scripts are their own; the OXT IDE's `revGeneral` and geometry-cache stamps were removed).
  They are files in `web/ide/`, named in its `index.txt`; the page reads them when served and the single-file build carries them (`XT_IDE_STACKS`); Tools > Align & Distribute, Text Palette, and Window Manager call `xtShowPalette` (`ide.xt`), and the Windows menu counts them as the IDE's (`xtPaletteNames`).
  Next: they follow the selection and the windows by subscribing (PUB-1) instead of polling, use the IDE's names instead of OXT's (`revMenuBar`, `rev...` stacks), and get what the engine lacks (`relayer`, `the disabled`, a tree view, TRV-1).
  The maintainer's Property Inspector adds its features to IDE-5's (JSON for arrays, a confirm before naming several objects, Shift-Return); Paint Tools keeps MetaCard's paint palette (X11, with its notice) without the window decorations from other authors' scripts (decided 2026-12-22).
**The objects' menu (IDE-12, maintainer, 2026-12-16: modular and extensible, as the rest of the IDE):** in edit mode a right click selects what is under the mouse and sends `xtObjectMenu` to the card; the library shows a hidden button's text with `popup button` (MNU-30).
  Its items are a list any stack adds to with `xtAddObjectMenuItem`, and the IDE's own are in the same list.
**Find and Replace, Go to Line (IDE-13, 2026-12-16):** the Edit menu's items, on the front Script Editor, with a bar above the script.
  The page puts changes in as typing is (`changeText` in `backend.mjs`), so Undo takes them back.
**The IDE's windows can't be edited by hand (IDE-14, maintainer, 2026-12-16):** each is made with `cantModify` true, so with any tool its controls are used, not selected or moved, and the Edit menu leaves objects selected in another stack alone while one is in front.
**Undo in text fields (KEY-12, 2026-12-16):** the page keeps each field's changes itself (`textUndo` in `backend.mjs`), since Chrome forgets a field's own when it is drawn again or moved (tried 2026-12-16).
  A word typed is one step, up to 500 are kept, and a text a script sets starts afresh; the Edit menu's Undo and Redo do it in the Script Editor when it is in front.
**Indentation and lookup (IDE-15, IDE-16, 2026-12-16):** Tab in the Script Editor indents the whole script (`xtIndentScript` in `ide.xt`, plain xTalk, so a stack can handle `xtEditorIndent` its own way); text in quotes and comments isn't taken for code, and `end <handler>` closes whatever was left open.
  Edit > Look Up in Dictionary opens the dictionary's page at a word (`#word=`).
`completion.rs` finds them and runs nothing: snippets, the script's words (nearest first), the words of the field's `xtCompletionText`, then the language's from `completion-words.txt`, which a test keeps the same as the dictionary (DIC-5: `XT_UPDATE=1 cargo test -p xt-core --test dictionary completion` writes it).
Tab takes the one marked; Return only after an arrow key, so it never replaces a word by surprise; nothing is offered in comments, strings, or a snippet's stops.
Snippets are plain text (`the xtSnippets`; the standard ones are `snippets.txt`, each tested to compile); a person's own are in `Snippets.txt` in the support folder and take the place of standard ones with the same name.
The page keeps the list and the stops (`completionKeys`, `completionOffers` in `backend.mjs`); text goes in as if typed, so it can be undone.
Pages run with `#autorun` (the browser tests) don't open it, so a test's script has the engine to itself.
Its names are plain, never `rev...` (maintainer, 2026-12-05: none of the new IDE's names begin with `rev`; MetaCard's are fine, and a name imported scripts need is asked about first).

**The View menu (MNU-37, maintainer, 2026-12-20):** the Tour's own Go and Look menus moved into the page's menu bar: First, Previous, Next, and Last Card (as `doMenu` to the front stack's card, so a stack may handle them), then Light, Dark, and System Appearance, which set the front stack's `stackAppearance`, the one it has marked. A front palette is left alone. The Tour has no menubar now.

**New Stack (MNU-22, maintainer, 2026-12-10):** the page's File menu starts with New Stack, which makes an empty stack in a window of its own, named as LiveCode names them: "Untitled 1", or the next number no open stack has.
**A menu gets mouseDown before it opens (MNU-23, 2026-12-10, as in LiveCode and OpenXTalk, where scripts fill menus then):** a click on a menu of a menubar, the screen's or a window's, sends the menu button `mouseDown`, waits for it, and opens the menu with its items as they are then (`buildMenubar` in `backend.mjs`); the Windows menu fills itself this way (WIN-35).
The native app's system menus don't get mouseDown yet, so they show a menu's text as it was last set.
- IDE-17 (maintainer, 2026-12-17): a script field (one with `xtColorScript`) keeps its quotes plain: the system's smart quotes, spelling and autocorrect are off there, and a curly quote typed or pasted becomes `"` or `'` as it arrives; other fields keep the system's ways.
