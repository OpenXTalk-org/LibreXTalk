# One native window per stack (design)

Status: **decided, 2026-12-11** (maintainer: "this could serve as a baseline 'native' deploy for apps, then we will do the native UI Toolkit APIs later and we can still test syntax this way").
Steps 1 and 2 are built, and step 3 for modal windows and alerts (section 6); the rest is not.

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

## 6. Steps

1. **Proof of concept (done 2026-12-11, macOS):** `web/poc-windows.html` with `apps/xt-app` allowing blank windows; two stacks in two system windows, one engine. Checked: `send` to another stack, a handler found through `start using`, `pass` to the stack script, one stack's handler changing another window's field, and `this stack` following the front window.
2. **The player and the development page in system windows (built 2026-12-11):** in a native app, `screen.mjs` draws each stack into a system window of its own (`#drawSystemWindows`), frameless, with the drawing code a browser uses and the page's styles copied in.
   The player's own stack keeps the app's first window (STA-4), and the other stacks get windows once it has it; the development page (`allInSystemWindows`) gives every stack one, the Message Box included, and keeps its tools, editor, and console in the first window.
   While developing, the development environment's menus stay in the system's menu bar and a stack's own are drawn in its window (STA-18).
   Known limit: closing a window can't be refused; a stack whose `closeStackRequest` doesn't pass gets a new window, until the app asks the page before closing.
   The front system window is the topStack (STA-15); a move or resize the person makes is seen twice a second, once the window keeps still, and sent as `moveStack` or `resizeStack`; closing a window sends `closeStackRequest`, and a stack a script won't let close gets a new window (STA-16); a script that moves or resizes a stack moves its window, allowing for the system's frame.
   If the app won't open a window (or a browser blocks it), every stack is drawn in the page as before.
   Tested in Chrome, standing in for the app (`web/browser.test.mjs`, with Chrome's pop-up blocker off in `tools/cdp.mjs`).
3. **Modes (STA-17):**
   **Built 2026-12-11:** a `modal` stack's window, or the window an `answer` or `ask` shows in, leaves the other stacks' windows inert (no clicks or keys) until it closes, and comes back to the front when another window does; the player's own stack waits too, but the development page's tools, editor, and console stay usable, so a stuck dialog can be looked into.
   The page's dialogs show in the front stack's window, not in the first window behind it.
   On macOS `answer` and `ask` are the system's alerts (STA-20, maintainer, 2026-12-11): `NSAlert`, app-modal, the first button the default as on the page, `ask` with a text field; the app answers the page's `alert` request, and if it can't, the page shows its own dialog.
   Tested: the page side in Chrome (`web/browser.test.mjs`), the request in `web/test.mjs` and `apps/xt-app` tests, the alerts by hand on macOS.
   **Not yet:** palettes and modal windows floating above the app's other windows.
   That needs the app to make the windows itself (`NewWindowResponse::Create`, a `tao` window it keeps) instead of letting `wry` make them, so it can set their levels; a palette then floats while the app is in front and drops back when another program is, as Mac palettes do.
4. **The development environment in windows** (STA-19).
5. **Windows and Linux,** checked in CI.
