# Field notes

Problems the maintainer noticed while using libreXTalk, with what became of each. IDs are FN-n; each becomes a rule and a test when it is fixed.

| ID | Date | Where | Noted | Status |
|---|---|---|---|---|
| FN-1 | 2026-12-14 | stacks opening | A stack that opens with no position of its own should be placed with its center at the screen's center (`the screenLoc`); if it doesn't fit in the working screenRect, its topLeft goes at the working screenRect's topLeft instead. Only for a stack with no saved position (maintainer, 2026-12-14); a saved stack opens where it was. | open |
