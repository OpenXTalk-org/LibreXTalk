# Field notes

Problems the maintainer noticed while using libreXTalk, with what became of each. IDs are FN-n; each becomes a rule and a test when it is fixed.

| ID | Date | Where | Noted | Status |
|---|---|---|---|---|
| FN-1 | 2026-12-14 | stacks opening | A stack that opens with no position of its own should be placed with its center at the screen's center (`the screenLoc`); if it doesn't fit in the working screenRect, its topLeft goes at the working screenRect's topLeft instead. Only for a stack with no saved position (maintainer, 2026-12-14); a saved stack opens where it was. | open |
| FN-2 | 2026-12-14 | pulldown menus | Submenus of a pulldown button are cut off at the edge of the root menu (the maintainer's "GM InstumentNames menu with catagories" OXT stack, one-window IDE app, macOS). Cause: a menu with `menuLines` scrolls (BTN-13, `overflow-y: auto`), and its submenus were placed inside it, so it clipped them. Fixed 2026-12-14: a submenu is placed beside its menu (`closeSub` in `web/backend.mjs`). Still to do: keep every menu inside the window (open a submenu to the left, shift a menu up, scroll one taller than the window), as desktop menus do, for the page's own window manager when there is no system one. | fixed; keeping menus inside the window is open |
| FN-3 | 2026-12-14 | `idle`, `the idleRate` | A real OXT stack uses `the idleRate`, which libreXTalk doesn't have. Checked: the `idle` message itself is never sent either (the engine only knows its name), so `on idle` handlers never run. To build together: `idle` sent to the current card when nothing else runs, `the idleRate` (milliseconds between idles) and `the idleTicks`, only to scripts that handle `idle` (no message flooding). | open |
