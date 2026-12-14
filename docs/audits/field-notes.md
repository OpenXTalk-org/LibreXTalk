# Field notes

Problems the maintainer noticed while using libreXTalk, with what became of each. IDs are FN-n; each becomes a rule and a test when it is fixed.

| ID | Date | Where | Noted | Status |
|---|---|---|---|---|
| FN-1 | 2026-12-14 | stacks opening | A stack that opens with no position of its own should be placed with its center at the screen's center (`the screenLoc`); if it doesn't fit in the working screenRect, its topLeft goes at the working screenRect's topLeft instead. Only for a stack with no saved position (maintainer, 2026-12-14); a saved stack opens where it was. | open |
| FN-2 | 2026-12-14 | pulldown menus | Submenus of a pulldown button are clipped (seen with the maintainer's "GM InstumentNames menu with catagories" stack, an OXT stack, in the one-window IDE app on macOS). Likely cause, from the code: `openMenu` in `web/backend.mjs` places a menu at a fixed spot below its button and a submenu beside its item, with no keeping it inside the window (no flipping left or up, no scrolling when too tall); in the one-window app every stack shares one web view, so a menu still can't pass that window's edge. Fix: keep every menu inside the viewport (flip, then scroll), and in the native app consider the system's own popup menus. | open |
