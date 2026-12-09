# More standard controls (design)

Status: **agreed, 2026-12-09** (maintainer: the controls and their order). Step 1 is built.
libreXTalk's parts get the controls other xTalks offer, so their scripts and stacks work unchanged: more button styles, list fields, table fields, tree views, grids, and timers.

## 1. Decisions

- **Where other xTalks made a control a property of a field or button, libreXTalk does too** (2026-12-09): a list field is a field with list properties, a rectangle button is a button whose style is `rectangle`. Scripts from those dialects set the same properties.
  The Tools palette can offer them ready-made ("List Field", "Rectangle Button"): an ordinary field or button with those properties set.
- **Controls that were objects of their own become stand-ins** (2026-12-09): part definitions in the standard library (`part ... end part`, PRT-1), made of libreXTalk's parts, as the SVG Icon widget's stand-in is (WID-1): a tree view, a grid, a timer. A new stand-in needs no Rust.
- **The order** (maintainer, 2026-12-09): 1. button styles, 2. list fields, 3. table fields, 4. tree views, 5. grids, 6. timers.

## 2. The controls

| Step | Control | How | Dialects |
|---|---|---|---|
| 1 | Button styles: `transparent`, `opaque`, `rectangle`, `roundRect`, `shadow`, `oval`, `default` | the button's `style` (BTN-4) | HyperCard 2.x (all of these); LiveCode and OpenXTalk (all but `default`; `oval` to check) |
| 2 | List fields: lines chosen by clicking | field properties: `autoSelect`, `multipleLines` (HyperCard 2.2); `listBehavior`, `multipleHilites`, `toggleHilites`, `hilitedLines` (LiveCode, OpenXTalk) | HyperCard 2.2, LiveCode, OpenXTalk |
| 3 | Table fields: columns, grid lines, cells | field properties: `tabStops`, `hGrid`, `vGrid`, cell editing | LiveCode, OpenXTalk; Oracle Media Objects (to check) |
| 4 | Tree view: a nested array shown as a tree | a stand-in, its properties as the tree view widget's | LiveCode, OpenXTalk (a widget) |
| 5 | Grid: rows and columns of data | a stand-in for the data grid; Oracle Media Objects' grid where it behaves alike | LiveCode, OpenXTalk (the data grid); Oracle Media Objects |
| 6 | Timer: sends a message on an interval | a stand-in over the engine's timers (TMR-1) | Oracle Media Objects |

Later: HyperCard 2.x's `popup` buttons (a menu in a button, with a title beside it), which need the menu button's handling (MNU-2).

## 3. Rules

| Rule | What |
|---|---|
| BTN-4 (built) | A button's `style` draws it: `standard` (the system's push button), `transparent` (no border, nothing behind: what is under it shows), `opaque` (filled, no border), `rectangle` (filled, a square border), `roundRect` (filled, a rounded border, a one-pixel shadow under its right and bottom edges), `shadow` (filled, a square border, a shadow under its right and bottom edges), `oval` (an oval border, nothing behind), `default` (a standard button with a heavier ring, for the button Return chooses). The colors a button or its owners set are used (THM-5); a style libreXTalk doesn't know is drawn as `standard`. Style names are matched without regard to case. |
| LST-1 (planned) | List fields. |
| TBL-1 (planned) | Table fields. |
| TRV-1 (planned) | Tree views. |
| GRD-1 (planned) | Grids. |
| TMR-7 (planned) | Timers. |

## 4. To check before each step

- Oracle Media Objects: its grid and timer objects' properties and messages, from its documentation (not at hand on 2026-12-09).
- Which HyperCard version brought the `default` and `oval` styles, and whether LiveCode and OpenXTalk draw `oval`.
- OXT-Beyond: how each control looks and what it sends, observed (it wasn't running on 2026-12-09).
