# More standard controls (design)

Status: **agreed, 2026-12-09** (maintainer: the controls and their order). Steps 1 and 2 are built.
libreXTalk's parts get the controls other xTalks offer, so their scripts and stacks work unchanged: more button styles, list fields, table fields, tree views, grids, and timers.

## 1. Decisions

- **Where other xTalks made a control a property of a field or button, libreXTalk does too** (2026-12-09): a list field is a field with list properties, a rectangle button is a button whose style is `rectangle`. Scripts from those dialects set the same properties.
  The Tools palette can offer them ready-made ("List Field", "Rectangle Button"): an ordinary field or button with those properties set.
- **Controls that were objects of their own become stand-ins** (2026-12-09): part definitions in the standard library (`part ... end part`, PRT-1), made of libreXTalk's parts, as the SVG Icon widget's stand-in is (WID-1): a tree view, a grid, a timer. A new stand-in needs no Rust.
- **The order** (maintainer, 2026-12-09): 1. button styles, 2. list fields, 3. table fields, 4. tree views, 5. grids, 6. timers.
- **Table fields are LiveCode's properties plus a `table` style** (maintainer, 2026-12-10): `tabStops`, `hGrid`, `vGrid` and cell editing as LiveCode has them, so its stacks and scripts work; and `set the style of field to "table"`, a shorthand that turns them on, with a header row. The Tools palette offers a ready-made Table Field. List fields come first, since a table's rows are chosen as a list's lines.
- **`mediaTalkAddressing`** (maintainer, 2026-12-10): OpenXTalk's glossary names a table's cell by column then row, MediaTalk's `cell r,c` row first; a field property, false by default (OpenXTalk's order), true for MediaTalk's order. **MediaTalk's names become synonyms where they mean the same** (maintainer, 2026-12-10): its dataSheet and pickList are kinds that extend field.
- **Data grids are imported for their data, not recreated** (maintainer, 2026-12-10, replacing the line below): LiveCode's data grid was a separate project later folded into the IDE, with libraries and a templates substack; recreating its API and templates isn't worth it. An imported data grid keeps its group (name, custom properties) and gets a locked table field inside with its rows, columns, labels and widths, plus an import note; its "Data Grid Templates" substack comes in as an ordinary stack.
- **The grid is the biggest to match** (maintainer, 2026-12-10; superseded by the line above): LiveCode's and OpenXTalk's data grid is the one stacks use most, so its scripting comes first; Oracle Media Objects' dataSheet and pickList (section 5) are a second source for what a spreadsheet-like control offers.

## 2. The controls

| Step | Control | How | Dialects |
|---|---|---|---|
| 1 | Button styles: `transparent`, `opaque`, `rectangle`, `roundRect`, `shadow`, `oval`, `default` | the button's `style` (BTN-4) | HyperCard 2.x (all of these); LiveCode and OpenXTalk (all but `default`; `oval` to check) |
| 2 | List fields: lines chosen by clicking | field properties: `autoSelect`, `multipleLines` (HyperCard 2.2); `listBehavior`, `multipleHilites`, `toggleHilites`, `hilitedLines` (LiveCode, OpenXTalk) | HyperCard 2.2, LiveCode, OpenXTalk |
| 3 | Table fields: columns, grid lines, cells | field properties: `tabStops`, `hGrid`, `vGrid`, cell editing | LiveCode, OpenXTalk; Oracle Media Objects (to check) |
| 4 | Array editor: a nested array shown as a tree | `arrayEditor`, a part of our own (maintainer, 2026-12-22: not called a tree view; named arrayEditor, not arrayViewer, the same day, since it edits); OpenXTalk's tree view widget opens as one, with that widget's property and message names as synonyms | LiveCode, OpenXTalk (the tree view widget) |
| 5 | Grid: rows and columns of data | a stand-in for the data grid; Oracle Media Objects' grid where it behaves alike | LiveCode, OpenXTalk (the data grid); Oracle Media Objects |
| 6 | Timer: sends a message on an interval | a stand-in over the engine's timers (TMR-1) | Oracle Media Objects |

Later: HyperCard 2.x's `popup` buttons (a menu in a button, with a title beside it), which need the menu button's handling (MNU-2).

## 3. Rules

| Rule | What |
|---|---|
| BTN-4 (built) | A button's `style` draws it: `standard` (the system's push button), `transparent` (no border, nothing behind: what is under it shows), `opaque` (filled, no border), `rectangle` (filled, a square border), `roundRect` (filled, a rounded border, a one-pixel shadow under its right and bottom edges), `shadow` (filled, a square border, a shadow under its right and bottom edges), `oval` (an oval border, nothing behind), `default` (a standard button with a heavier ring, for the button Return chooses). The colors a button or its owners set are used (THM-5); a style libreXTalk doesn't know is drawn as `standard`. Style names are matched without regard to case. |
| LFD-1 to LFD-4 (built) | List fields: see spec section 8. (Planned as LST-1; renumbered, since LST-1 became `the commandNames` and the other lists.) |
| TBL-1 to TBL-5 (step 1 built) | Table fields: columns, grid lines, the `table` style, header row, line height, MediaTalk's dataSheet and pickList: see spec section 8. Step 2 (TBL-6 to TBL-8, built): the `row`, `column` and `cell` chunks; step 3 (TBL-9 to TBL-11, built): editing cells, `openCell`/`closeCell`, soft returns. |
| TRV-1 | The `arrayEditor` part (maintainer, 2026-12-22): a nested array shown as rows indented by depth, a triangle to fold or unfold each array, its key and its value; a double-click edits a key or a value (built 2026-12-22: `arrayData`, `hilitedElement` as keys joined by commas, `readOnly`, `hiliteChanged`, `actionDoubleClick`; the names from LiveCode's published Tree View documentation, as OXT-Beyond's dictionary has no entry). Made of a list field, so every backend shows it. Used by the Property Inspector for array properties and by the Text palette; its tool moved from the Tools palette's Additional section (where OXT's Tree View widget is now) into Controls (maintainer, 2026-12-22). `com.livecode.widget.treeview` opens as one; that widget's names are to be taken from OXT-Beyond's dictionary and observed behavior, not its source. |
| TRV-2 | Setting the `hilitedElement` unfolds the arrays it is in, so the chosen row shows (2026-12-22). |
| GRD-1 (built) | Importing data grids as table fields with their data (see the decision above): spec section 8. |
| TMR-7 (planned) | Timers. |

## 4. To check before each step

- Oracle Media Objects: its grid and timer objects' properties and messages, from its documentation (not at hand on 2026-12-09).
- Which HyperCard version brought the `default` and `oval` styles, and whether LiveCode and OpenXTalk draw `oval`.
- OXT-Beyond: how each control looks and what it sends, observed (it wasn't running on 2026-12-09).

## 5. Oracle Media Objects' tables (read 2026-12-10)

From the MediaTalk Reference (Oracle Media Objects 1.0.4.9), as mirrored at hypercard.org: facts in our own words, for design only.

- Two objects: the **pickList**, a scrolling list of rows and columns for choosing rows, and the **dataSheet**, a spreadsheet-like grid with row and column labels, its cells edited in place unless its `lockText` is true (then it acts as a pickList).
- **Cells as chunks:** `cell r,c of`, `cell r1,c1 to r2,c2 of`, `row n [to m] of`, `col n [to m] of`, nested (`row 1 of col 1 of`); several cells come back as tab-separated columns and return-separated rows; `put ... into cell r,c of`.
- **Properties:** `colDelim` and `rowDelim` (tab and return) for data put or imported; `colNames` (the headers, one a line; default `col 1`, `col 2`); `colWidth` (all columns: 150 in a pickList, 100 in a dataSheet); `rowHeight` (17); `colResize`; `multiHilite` (true); `horizontal`/`vertical scrolling` and `scrollPosition`; `lockText`.
- **Commands and functions:** `insert row|col n [to m] into`, `delete row|col|cell`, `sort <dataSheet> by row|column n [ascending|descending] [as number]`, `hilite`/`unhilite row n of`, `the hilitedRows` (by commas), `the matchedRows`/`matchedCols of <dataSheet> where "<condition>"`, `the visibleRows`/`visibleCols`, `import <file> into`.
- **Messages:** `mouseDown`, `mouseUp`, `mouseStillDown` and `doubleClick` get the row and column clicked (row 0 is a column label, column 0 a row label); `openCell` and `closeCell` (row, column) when a cell is entered and left after a change; `scroll` (H or V).
- For libreXTalk: the cell chunks and the click parameters fit a table field and the grid as well; they are kept in mind for steps 3 and 5, not yet decided.
