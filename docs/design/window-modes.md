# Window modes (design)

Status: **proposed, 2026-12-09** (maintainer's direction). Nothing here is built beyond what section 3 lists.
A stack's window has a mode: how it behaves among the other windows (which ones it stays above, what it blocks).

## 1. The reference

**freedesktop.org's Extended Window Manager Hints (EWMH 1.5), with the ICCCM under it, is the primary reference** for window behavior (maintainer, 2026-12-09): window types, window states, transient windows, allowed actions, and the stacking order.
Openbox and most other X11 and Wayland window managers follow it, so a mode defined in its terms means the same everywhere: in the page, which is its own window manager (5.23), and in a native backend, which asks the system's window manager.
Other references are secondary: they back the spec up and supply names, but where they differ, EWMH decides behavior.

- The xTalk dialects supply the names scripts use, and their synonyms: HyperCard 2.x and HyperZebra, OpenXTalk and OXT-Beyond.
- OpenStep and Cocoa (window levels, panels, sheets, drawers) and the classic Mac Toolbox (window kinds) are supporting references.

For now, libreXTalk has the modes that today's xTalk implementations share (maintainer, 2026-12-09).
How a frame looks (HyperCard's `picture` window styles, the Toolbox's window kinds, HUD panels) is a later design.

## 2. The page is the window manager

HTML has no window manager: a web page is one rectangle, and nothing in the browser moves, stacks, or decorates windows inside it.
So the web engine emulates a desktop itself (5.23): `web/backend.mjs` is the window manager, and plays the spec's window-manager side, doing for stacks what Openbox does for X11 programs (WIN-29).

- **The engine is the client:** each open stack says what it is, by its mode and properties, which section 4 turns into EWMH's type, states, and transient-for window; the engine never draws or stacks windows itself.
- **The page is the window manager:** it reads those, stacks the windows by the spec's layers (section 5), draws their frames (themes, 5.25) with only the buttons for the actions a window allows, makes the windows that a modal one blocks inert, and moves, resizes, minimizes, and maximizes them, telling the engine (`moveStack`, `resizeStack`, `iconifyStack`).
- **The screen** (maintainer, 2026-12-09): in a browser, the whole web page is the screen, `screen 1` (`the screenRect`); on the test page only a part of it is, the screen area, leaving room beside it for the log and console used in testing and debugging. Either way the menu bar along its top leaves a working area below it, as a desktop leaves room for its docks (WIN-4, WIN-22).
- **A native backend** (a desktop app around the page, WIN-28) gives the same answers to the system's window manager instead, so a stack behaves alike in a browser and on a desktop.

Behavior the browser can't give (a window above other programs, for example) is kept within the page: a `systemWindow` is above every window of the page, not of the computer.

## 3. What is built

- `toplevel`, `modeless`, `palette`, and `modal`: `the mode of stack` (read-only), the commands `toplevel stack`, `modeless stack`, `palette stack`, `modal stack`, and `go stack ... as <mode>` (WIN-2).
- A modal window is above everything, with the rest dimmed and inert, and its opener waits until it closes (WIN-11); palettes stay above ordinary windows (5.23).
- `as sheet` after `answer`, `ask`, and `open stack` is read and set aside (DLG-7).
- With no screen at all (the `xt` command-line program), stacks open, get their messages, and run without windows; `the environment` is `command line`.

## 4. The modes

Each mode is defined by its EWMH window type, states, and `WM_TRANSIENT_FOR` (the window it belongs to); the script's name comes from the xTalk dialects.

| EWMH 1.5 (primary) | Behaves, by the spec | Mode | xTalk dialects | OpenStep, Cocoa | Classic Toolbox |
|---|---|---|---|---|---|
| type `NORMAL`, not transient | an ordinary top-level window (5.6) | `toplevel` | the card window (HyperCard, HyperZebra); `toplevel` (OpenXTalk, OXT-Beyond) | normal window level | document windows |
| type `DIALOG`, transient for the program's windows, not `MODAL` | a dialog that blocks nothing; kept above the windows it is transient for (9.10) | `modeless` | `modeless` (OpenXTalk, OXT-Beyond) | a panel at the normal level | movable dialogs, not modal |
| type `DIALOG`, state `MODAL`, transient for the program's window group | modal for every window of the group (5.7); above them (9.10) | `modal` | `answer` and `ask` (every dialect); `modal` (OpenXTalk, OXT-Beyond) | modal panel level | modal dialog boxes |
| type `DIALOG`, state `MODAL`, transient for one window | modal for that window only (5.7); above it (9.10) | `sheet` | `sheet`, `as sheet` (OpenXTalk, OXT-Beyond) | a sheet (Cocoa) | none |
| type `UTILITY`, transient for the program's windows | "a small persistent utility window, such as a palette or toolbox" (5.6); above the windows it is transient for (9.10) | `palette` | `palette` windoids, floating windows (HyperCard 2.x, HyperZebra); `palette` (OpenXTalk, OXT-Beyond) | floating window level | floating windows (windoids) |
| type `UTILITY`, transient for one window, kept against its edge by the program | the spec has no drawer: a utility window of one window, which libreXTalk moves with it | `drawer` | `drawer` (OpenXTalk, OXT-Beyond) | a drawer (Cocoa) | none |
| any type, state `ABOVE` | "on top of most windows" (5.7), in the layer with docks (9.10) | the `systemWindow` property | `systemWindow` (OpenXTalk, OXT-Beyond) | status window level | none |
| no window | the program runs with no window mapped | (no screen) | HyperZebra's no-windows host; command-line use (OpenXTalk) | | |

Synonyms (WIN-27): `utility` (EWMH's name), `windoid` and `floating` (HyperCard's) for `palette`; `normal` (EWMH's) and `document` for `toplevel`; `dialog` (EWMH's) for `modeless`.
`the mode` always gives the canonical name.

## 5. Layers

EWMH's stacking order (9.10), from the bottom up, and what is in each layer:

1. type `DESKTOP`: none yet;
2. state `BELOW`: none yet;
3. every other window: `toplevel`, `modeless`, `palette`, `drawer`, `sheet`, and `modal`, where "windows that are transient for another window should be kept above this window";
4. type `DOCK` and state `ABOVE`: the page's menu bar along the top of the screen, and windows whose `systemWindow` is true;
5. a focused window with state `FULLSCREEN`: none yet.

Open menus are override-redirect windows (types `DROPDOWN_MENU`, `POPUP_MENU`), which a window manager doesn't stack: they are above all of these.

Within layer 3 the transient rule decides: a `sheet` or `drawer` is above its parent; `modeless`, `palette`, and `modal` windows are transient for the whole program, so they are above all its `toplevel` windows.
Among transients of the same windows the spec sets no order; libreXTalk keeps `modal` above `palette` above `modeless`, so a window that blocks is always reachable (WIN-24).

## 6. Rules

| Rule | What |
|---|---|
| WIN-23 (planned) | `sheet stack "x" [in stack "y"]`, `go stack "x" as sheet`, and `answer`, `ask`, `open stack ... as sheet`: modal for its parent only (the given stack, else the topStack), the parent inert and the rest usable; it hangs from under the parent's title bar, centered, and moves with it; the opener waits, as for `modal` (WIN-11); `the mode` is `sheet`. With no parent window, it is `modal`. |
| WIN-24 (planned) | The layers of section 5. |
| WIN-25 (planned) | `the systemWindow of stack`: true or false, saved with the stack; true is EWMH's state `ABOVE`, layer 4. |
| WIN-26 (planned) | `drawer stack "x" [at left|right|bottom] [of stack "y"]`, `go stack "x" as drawer`: a utility window of its parent, opening from that side of it (default left) and moving with it; `the mode` is `drawer`. |
| WIN-27 (planned) | The synonyms of section 4, in the commands and after `go ... as`. |
| WIN-28 (planned) | A native backend sets each window's `_NET_WM_WINDOW_TYPE`, `_NET_WM_STATE`, and `WM_TRANSIENT_FOR` as section 4 says, on X11 and on Wayland through its equivalents, and on other systems the nearest they have. |
| WIN-29 | The page is the window manager (section 2): it stacks, draws, and moves windows as the spec's window manager does, from what each stack's mode and properties ask for; the engine only asks. Built for the modes section 3 lists (5.23); each new mode extends it. |
| WIN-30 (planned) | Window shapes (maintainer, 2026-12-09): `the windowShape of stack` (OpenXTalk, LiveCode) names an image whose opaque pixels are the window's shape; the window has no frame, only that shape is drawn, and only it takes clicks; 0 or empty gives the rectangle back. The page draws it with a mask over the window; a native backend asks for a shaped window where the system has one (X11's SHAPE extension, an input region and a transparent surface on Wayland, a window with no background on macOS and Windows); with no screen (the command line) it is kept and does nothing. |

## 7. Later, from the same spec

- More states, as stack properties: `FULLSCREEN`, `SHADED` (the classic Mac's WindowShade too), `STICKY`, `SKIP_TASKBAR`, `DEMANDS_ATTENTION`, `BELOW`.
- `the decorations` (WIN-7) matched to EWMH's allowed actions: `MOVE`, `RESIZE` (and `the resizable`), `MINIMIZE`, `MAXIMIZE_HORZ` and `MAXIMIZE_VERT`, `SHADE`, `CLOSE`.
- More types, if xTalk scripts need them: `SPLASH`, `TOOLBAR`, `NOTIFICATION`, `TOOLTIP`.

## 8. Steps

1. This design, then sheets (WIN-23) with the layers (WIN-24).
2. `systemWindow` (WIN-25) and the synonyms (WIN-27).
3. Drawers (WIN-26).
4. Native backends (WIN-28), when there is one for Linux.

## 9. Not yet checked

- OXT-Beyond's dictionary entries for `sheet`, `drawer`, `systemWindow`, and `mode` (it wasn't running on 2026-12-09): the names in section 4 follow how they are commonly documented and are checked before each is built.
- Openbox's help pages (openbox.org/help/Applications, read 2026-12-09) say per-application settings can match a window's type, but list neither the type names nor whether Motif decoration hints are honored.
- SuperCard's window styles: which are modes (synonyms here) and which are frame looks.

## 10. Sources

Primary:

- Extended Window Manager Hints 1.5 (freedesktop.org, 29 November 2011, updated 2013-01-25), sections 5.6 to 5.8 (types, states, allowed actions), 9.3 (transient windows), 9.10 (stacking order); read 2026-12-09.

Secondary:

- HyperZebra 3.0.3 (MIT): its window styles and palettes, read for design (`src/core/PictureWindows.java`, 2026-12-09).
- OpenStep and Cocoa window levels, panels, sheets, and drawers: published API documentation, as remembered; GNUstep's API reference for the same, docs only (its LGPL source is not read).
- The classic Mac Toolbox's window kinds: Inside Macintosh, as remembered.
