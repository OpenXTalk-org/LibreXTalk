# One native window per stack (design)

Status: **decided, 2026-12-11** (maintainer: "this could serve as a baseline 'native' deploy for apps, then we will do the native UI Toolkit APIs later and we can still test syntax this way").
Steps 1 to 4 are built, step 3's window kinds on macOS only (section 6); step 5 is not.

## 1. The decision

A native app (STA-3) shows each open stack in its own window from the operating system's window manager, not as a window that the page draws inside one big window (STA-11).
The stack's card, controls, and everything else are still drawn by the web page, with the same drawing code as in a browser (`web/backend.mjs`).
This is the **baseline native deploy**: an app that looks and behaves like a desktop program (separate windows, the system's title bars, the system's menu bar), with one engine and one drawing code everywhere.
Native toolkit backends (real AppKit, Win32, GTK controls; roadmap D) come later, and replace only the drawing; scripts and syntax can be tested in this baseline meanwhile.

## 2. How it works

- **One engine, many windows (STA-12):** one web view, the engine's, runs the engine (wasm) and the page's code. Every other window is a web view that the engine's page opens with `window.open`; the app answers with a real system window (`wry`'s new-window handler, `NewWindowResponse::Allow`), whose web view shares the engine page's scripts. The page draws a stack's card straight into its window's document.
- **Only blank windows (STA-13):** the app lets the page open `about:blank` windows only; anything else (a site in a browser part, a link) is refused, so no web content can open system windows.
- **The message path does not change (STA-14):** every event from any window goes to the one engine, which runs it exactly as now: button, card, background, stack, stacks in use, the standard library, the engine; `send`, `call`, `pass`, `dispatch`, and `start using` work across windows because there is only one engine.
- **The front window is the topStack (STA-15):** when a system window comes to the front, the page tells the engine (`windowAction` `focus`), so `the topStack`, `the defaultStack`, and `this stack` follow it, and `resumeStack` and `suspendStack` are sent as now.
- **The system's window manager moves, sizes, and closes (STA-16):** moving or resizing a window sends `moveStack` and `resizeStack` and sets the stack's rect; the close button sends `closeStackRequest` and closes the stack as now; a script that sets a stack's rect, title, or visibility moves, renames, or shows its window. Minimizing is the system's (`iconifyStack`, `unIconifyStack`).
- **Modes (STA-17):** the window-manager side of each mode (`docs/design/window-modes.md`, WIN-28) maps to the system's: a palette floats above the app's other windows, a modal dialog is an app-modal window (a sheet where the system has them, later), and `systemWindow` floats above other programs' windows where the system allows it.
- **Menus (STA-18):** in a standalone, the front stack's menubar is the system's menu bar (STA-6, unchanged). While developing (maintainer, 2026-12-11: "can the IDE global menubar be the mainStack?"), the development environment's menus (its Menubar stack, the defaultMenubar) stay the system's menu bar whatever stack is in front, and a stack's own menubar is drawn at the top of its window, as OpenXTalk's IDE shows it with `the editMenus` true on a Mac.
- **The IDE (STA-19):** the development environment's parts (Message Box, Script Editor, tools, inspectors) are stacks, so each gets its own window too; the test page's panel layout stays for browsers.

## 3. Browsers

In a browser the page stays its own window manager (5.23): separate windows would be pop-ups, which browsers block or decorate.
So the choice is made where the page starts: in a native app, system windows; in a browser, drawn windows.
Everything else (the engine, the drawing, the message path) is the same code.

## 4. Costs and risks

- Every window is a web view: a few are cheap, dozens may cost memory and time to open.
- Styles and fonts are copied into each window when it opens.
- Dragging between stacks becomes dragging between windows (later).
- Window positions: the system gives the outer frame; the stack's rect is its content, as now (STA-4's sums).
- `wry` supports this on macOS, Windows (WebView2, same environment), and Linux (WebKitGTK, related view); only macOS has been tried.

## 5. Rules

| ID | Rule |
|---|---|
| STA-11 | A native app shows each open, visible stack in its own system window. |
| STA-12 | One engine runs in the app's first web view; other windows are web views it opens and draws into. |
| STA-13 | The app opens only blank windows for the page; other new-window requests are refused. |
| STA-14 | Events from every window go to the one engine; the message path is the same as in a browser. |
| STA-15 | The system's front window is the topStack and the defaultStack. |
| STA-16 | Moving, resizing, minimizing, and closing a system window reach the engine as the same messages as in a browser, and the stack's properties move its window. |
| STA-17 | A stack's mode maps to the system's window kinds and levels (WIN-28). |
| STA-18 | In a standalone, the front stack's menubar is the system's menu bar (STA-6); while developing, the development environment's menus are, and a stack's own are drawn in its window. |
| STA-19 | The development environment's stacks get their own windows too. |
| STA-20 | Where the system has alerts (macOS), `answer` and `ask` are the system's app-modal alerts; elsewhere the page's dialog shows in the front stack's window. |
| STA-21 | Where the app makes the stacks' windows itself (macOS), it sets each one's kind: a palette floats above the stacks and hides while another program is in front; a modal window is above those; a close box only asks, so a stack that won't close keeps its window. |
| STA-22 | A standalone whose stacks all have windows the app made hides the engine's window and ends when its last stack closes; the development page keeps its window as the Console, a tool window for debugging, with no stand-in screen, hidden until Tools > Console shows it (IDE-3). |
| STA-23 | `node tools/standalone.mjs --ide --one-window` builds a separate app, "libreXTalk One Window", with every stack in the IDE's one window, as the browser page shows them (maintainer, 2026-12-12). |
| STA-24 | The web view's own context menu (Reload, Inspect Element) doesn't show over a stack, in its own window or in the page: a right click there is the stack's, for menus scripts show. A browser part's page keeps its own (maintainer, 2026-12-12). |
| BDR-3 | In a native app that makes the windows, the backdrop is a frameless system window of its own covering the main screen below the menu bar, kept behind every other window, hidden while another program is in front if the hideBackdrop is true. |

## 6. Steps

1. **Proof of concept (done 2026-12-11, macOS):** `web/poc-windows.html` with `apps/xt-app` allowing blank windows; two stacks in two system windows, one engine. Checked: `send` to another stack, a handler found through `start using`, `pass` to the stack script, one stack's handler changing another window's field, and `this stack` following the front window.
2. **The player and the development page in system windows (built 2026-12-11):** in a native app, `screen.mjs` draws each stack into a system window of its own (`#drawSystemWindows`), frameless, with the drawing code a browser uses and the page's styles copied in.
   The player's own stack keeps the app's first window (STA-4), and the other stacks get windows once it has it; the development page (`allInSystemWindows`) gives every stack one, the Message Box included, and keeps its tools, editor, and console in the first window.
   While developing, the development environment's menus stay in the system's menu bar and a stack's own are drawn in its window (STA-18).
   Known limit: closing a window can't be refused; a stack whose `closeStackRequest` doesn't pass gets a new window, until the app asks the page before closing (done on macOS in step 3, STA-21).
   The front system window is the topStack (STA-15); a move or resize the person makes is seen twice a second, once the window keeps still, and sent as `moveStack` or `resizeStack`; closing a window sends `closeStackRequest`, and a stack a script won't let close gets a new window (STA-16); a script that moves or resizes a stack moves its window, allowing for the system's frame.
   If the app won't open a window (or a browser blocks it), every stack is drawn in the page as before.
   Tested in Chrome, standing in for the app (`web/browser.test.mjs`, with Chrome's pop-up blocker off in `tools/cdp.mjs`).
3. **Modes (STA-17):**
   **Built 2026-12-11:** a `modal` stack's window, or the window an `answer` or `ask` shows in, leaves the other stacks' windows inert (no clicks or keys) until it closes, and comes back to the front when another window does; the player's own stack waits too, but the development page's tools, editor, and console stay usable, so a stuck dialog can be looked into.
   The page's dialogs show in the front stack's window, not in the first window behind it.
   On macOS `answer` and `ask` are the system's alerts (STA-20, maintainer, 2026-12-11): `NSAlert`, app-modal, the first button the default as on the page, `ask` with a text field; the app answers the page's `alert` request, and if it can't, the page shows its own dialog.
   Tested: the page side in Chrome (`web/browser.test.mjs`), the request in `web/test.mjs` and `apps/xt-app` tests, the alerts by hand on macOS.
   **Built 2026-12-11, macOS (STA-21, STA-22, BDR-3; maintainer, 2026-12-11: "the sand in screen, we don't need that on desktop ... can we hide the window, we will probably want a 'backDrop' window for presentations which always stays behind all other stack windows", and "keep the console as like a tool bar window for debugging"):**
   the app makes each stack's window itself (`NewWindowResponse::Create`, a `tao` window and a web view on the page's configuration, `apps/xt-app/src/toolkit/children.rs`) and keeps it.
   The page numbers its windows (`seq`) and says where it asked for each, so the app finds the one it made; then it sends each window's kind, title, and content rect whenever they change (`stackWindow`), and closes it with `closeStackWindow`.
   The app sets the kind with `NSWindow` levels: a palette at the floating level and hidden while the app is in the background (`hidesOnDeactivate`), as Mac palettes are; a modal window at the modal-panel level; the backdrop below the normal level, frameless, without a shadow, and not movable.
   The app tells the page of moves and resizes (`windowMoved`), the front (`windowFocused`), and close boxes (`windowCloseAsked`); a close box sends `closeStackRequest`, and the window closes only if the stack does, which ends step 2's known limit there.
   A standalone puts its own stack in a system window too, hides the engine's window, and quits when its last stack closes; the development page hides its stand-in screen and keeps its window as the Console.
   Elsewhere (Windows, Linux) `wry` still makes the windows and the page moves them, as in step 2.
   Tested: the page in Chrome standing in for the app (`web/browser.test.mjs`), the requests in `apps/xt-app` tests; by hand on macOS: see the pull request.
4. **The development environment in windows (STA-19), built 2026-12-11:**
   the IDE's stacks (the Tools palette, the Message Box, the Dictionary, a person's stacks) each have a system window, the palettes at the palette level; the development page's own window stays as the Console, with the stack files.
   `node tools/standalone.mjs --ide` builds the IDE itself as a native app (`libreXTalk.app` on macOS, id `org.librextalk.ide`): the development page as one file, with the dictionary's page carried inside, since the app has no `dictionary.html` beside it; Help > Dictionary shows that copy as the browser part's `htmlText` (IDE-1), and links to places in a page given as `htmlText` scroll there instead of leaving the part blank (PRT-15).
   Found and fixed by trying it: a system window's focus can be reported after its stack closed, and it opened the stack again (the first stack and the Tour's windows took turns at startup); the engine's `focus_stack` now leaves a closed stack closed, and the page ignores a window it no longer keeps (STA-15).
   Text is measured (MSR-1) in a hidden card that is still laid out while the page's own screen isn't shown, so the Tools palette's columns fit their labels.
   Tested: the startup, measuring with the screen hidden, and in-page links in Chrome (`web/browser.test.mjs`); the carried dictionary in `web/test.mjs`; the closed stack in `crates/xt-core/src/tests/windows.rs`; by hand on macOS: the Dictionary, its links, the Tools palette's layout, the Message Box.
   Found by the maintainer trying it (2026-12-12: "every button ... takes two clicks", "the geometry management doesn't work well", "the stack windows are always resizable"), and fixed on macOS:
   a click on a window that isn't in front presses what it is on, not only bringing the window forward (`with_accept_first_mouse`, as on Mac palettes);
   the page sends each window's `resizable` and its `minWidth`, `minHeight`, `maxWidth`, and `maxHeight` (WIN-20), and the app sets them, so the system's own resize stops at the stack's limits;
   the real cause of the two clicks was the page's: a press in a stack's own window listened for its release on the engine page's window, where it never came, so when bringing the window forward redrew the button (and the browser sent no click) no `mouseUp` was sent, and drawing a control with a tool, moving one, or dragging a selection box never ended; the release is now heard on the window pressed in;
   the system moves a window at once but sizes it a moment later, so placing a window for a script was reported back as a move with the old size, which set the stack back to it: the app's own moves on the way to a place aren't reported (half a second at most);
   during a drag the app remembers the places and sizes it reported and doesn't set the window back to one when the page answers late, which pulled the window against the drag, and the page gives the engine only the latest move or resize waiting, so the stack's geometry (GEO-1) runs once per step it can keep up with.
   Checked by hand on macOS: one click on a button in a window behind runs its `mouseUp`; one click chooses a tool in the Tools palette and one drag draws the control; a script's new rect for a stack stays.
   The Tour is not resizable; the Message Box and the Dictionary follow a resize with their geometry, and the Tools palette reflows its columns (maintainer, 2026-12-12: "message box, Tools and Dictionary should have geometry so the contents adjust when resized"); the app measures a stack's window by its web view, as the view tao measures stays at its first size once wry puts its own in the window's place (so no resize by hand was heard before; checked by hand on macOS 2026-12-12 with the Message Box, the Dictionary, and the Tools palette); while the app places a window it ignores only the system's in-between states, so a drag on a window that resizes itself, the Tools palette, isn't lost.
   The Tools palette's window corner stays at its resize triangle: it fits itself back to its tools after every resize, the page tells the app again when a stack puts its size back, and a stack's effective rect in such a window has the app's title bar (WIN-16).
   While the person resizes a window the app holds the page's wishes for it until they let go, so a stack that fits itself to its contents doesn't flicker; an IDE built with `--one-window` keeps every stack in one window, a separate app (STA-23).
   The IDE's Console window starts hidden and Tools > Console shows it; its close box hides it, and Quit ends the program (IDE-3, maintainer 2026-12-12).
   Quit and the engine window's close box ask the page first, so the IDE can warn of unsaved stacks (IDE-4); a page that doesn't answer within a second can't keep the program from ending.
   Still open: a click on a field in a window that isn't in front brings the window forward but doesn't put the text cursor in the field; the app's Edit menu has only Undo and Redo, so Cmd+A (and likely Cut, Copy, Paste) doesn't reach a field.
5. **Windows and Linux,** checked in CI.
