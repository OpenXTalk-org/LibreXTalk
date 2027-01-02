# DataGrid stand-in (design draft)

Status: forms and tables built (steps 1 to 3), 2027-01-01. The maintainer asked for another look at a full stand-in for DataGrid 2; this would replace the decision of 2026-12-10 to import a grid's data only (GRD-1), which stays as the fallback.

**Sources.** LiveCode's published documentation (docs.livecode.com, "Data Grid"; lessons.livecode.com, "DataGrid"), what a grid does when it runs in OXT-Beyond, and the maintainer's own sample stacks, whose template scripts the maintainer allowed to be read. Never the library's own scripts (`revDataGridLibrary`). The sample templates hold some of LiveCode's default template text: they are run, never copied.

## 1. How a grid works

- A grid is a group. Its settings are the custom property set `dgProps`, its records `dgCache["data"]` by index, and their order `dgCache["sequencing"]`.
- `dgProps["row template"]` is a group on a card of a "Data Grid Templates" substack. A form copies it once for each row; a table looks in it for a control named after each column.
- The template's behavior fills a copy (`FillInData`), places its parts (`LayoutControl`), gives its long id (`dgDataControl`), and may draw the selection (`dgHilite`).
- Each copy knows its `dgIndex` (the record, which never changes), `dgLine` (its place now), and `dgControl` (the grid).
- `ResetList` takes fresh copies of the templates.

## 2. The test stack

The maintainer's "My MIDI Data Grid", a step sequencer, in several generations: samples of the AVMIDIPlayer, CoreMIDI, and FluidSynth extensions, and the Drum Grid x24x149.

- A form, `row height` 220, fixed, `cache controls` true. A record is a measure; one fits in the view.
- A row has 384 step buttons (12 notes by 32 steps), each using one shared behavior, and about 40 other controls. A record has 385 keys: the name, and for each step its hilite and icon.
- The buttons' behavior turns `mouseDown`, `mouseUp`, and `mouseRelease` into `dgMouseDown` and `dgMouseUp`, handled by the row's behavior and passed on to the grid's own script. These are the stack's own names, not messages of the grid's.
- What it needs of the grid:

| Kind | Names |
|---|---|
| Messages to the row | `FillInData`, `LayoutControl`, `selectionChanged`; `setProp dgHilite`; `getProp dgDataControl` |
| In a row | `dgLine`, `dgIndex`, `dgControl`, `dgProps[...]`, and the same as `dgProp[...]` |
| Grid properties | `dgData`, `dgText` (one line a record, for a form too), `dgHilitedLine`, `dgHilitedLines`, `dgHilitedIndex`, `dgDataOfLine[n]`, `dgRectOfIndex[n]`, `dgNumberOfRecords`, `dgVScroll`, `dgFocus` |
| Commands | `AddData` (with and without a line), `DeleteLine`, `SetDataOfLine`, `RefreshLine`, `ScrollLineIntoView`, by `dispatch`, by `send` with the arguments in the text, and called by name in a row |
| Keys | `rawKeyDown` dispatched to the grid |

## 3. Design

- **DGR-1: a part, not a stack.** The standard library defines the grid's handlers as a part over `group`, used by any group whose `dgProps["control type"]` is `Data Grid`. Its handlers come after the group's own script, where a behavior's do, so a row's `SetDataOfLine ...` finds them. The behavior an imported grid names, in a stack libreXTalk doesn't have, is kept for writing the file back.
- **DGR-2: records.** `dgCache` stays as it is saved, so a stack goes back to OpenXTalk with its data. An index is never used again while the grid is open.
- **DGR-3: rows.** Only the rows in view have copies, which are used again on scrolling. `cache controls` is kept, and makes a copy for each record only if measuring shows that it helps.
- **DGR-4: scripts do the filling.** The library calls `FillInData`, then `LayoutControl`, with the screen locked. The order is to be confirmed by watching a grid in OXT-Beyond.
- **DGR-5: names nobody has built** give an error that says so, never silence.
- Import makes a live grid when its template is there and its behavior compiles; otherwise GRD-1's table field, and a note says why.

## 4. Steps

1. **Measure first.** One row of the sequencer made, filled, and scrolled in the page. Goal: a new measure within 100 ms. If copying 420 controls is too slow, the engine gets a faster copy of a group before anything else is built.
2. **Forms:** the names in section 2. Done when the Drum Grid opens, shows its measures, scrolls, adds, deletes, and duplicates them, and steps are set by clicking and dragging, with its scripts unchanged.
3. **Tables:** column templates, the default column, headers, column widths by dragging, sorting, editing cells.
4. **A new grid** in the Tools palette: a table is built (DGR-17, 2027-01-01). A form, with its row template in a templates substack, is built too (DGR-18, 2027-01-01). Its settings are in the Inspector (DGR-19, 2027-01-01).
5. **DataGrid 2:** reordering by dragging is built (DGR-20, 2027-01-01); so is edit mode's action control (DGR-22, 2027-01-02), and swiping (DGR-23, the same day); animation is not. Dragging columns into another order isn't planned: LiveCode has no such thing (maintainer, 2027-01-02).

### Step 1, measured (2027-01-01, the maintainer's Mac)

- **The engine alone** (`xt`, optimized, the Drum Grid's own template and a record of its data): copying the row's 391 controls 6 to 7 ms, filling its 384 steps with the template's loop 10 ms, moving it under 1 ms, deleting it 21 ms.
- **The page** (headless Chrome, 384 plain buttons sharing a behavior, no icons), from the click to the drawn change: one row filled again about 50 ms, moved 5 pixels 42 to 49 ms, a second copy made and filled 87 ms.
- **Every row on the card slows every change**, by about 40 ms each: with four rows a 5-pixel move takes 155 ms. Of that, 100 ms is the engine describing the whole card again, and about 40 the page comparing and drawing it.
- So a new measure meets the goal, and smooth scrolling doesn't, with even one row. Before the grid, the engine should keep the description of a part that hasn't changed, and the page should skip a group whose description is the same; that would help every card with many controls.
- **Done (BKD-5):** the front card's parts were described, written, and read twice. Once is a third faster: one row moved in 28 ms, filled again in 33; with four rows, 95 and 102.
- **Done (BKD-6 to BKD-8):** only controls that changed are described, sent, and drawn, in groups too. One row of four filled again: about 50 ms, from 160. Rows that stay as they are cost almost nothing now.
- **What is left:** moving or copying a group still describes and draws everything (100 ms with four rows), since the rects of all its parts change.
- **Scrolling** should move one layer: a group's `vScroll`, not its `top`, which changes the rect of every part in it.
- **Goal** (maintainer, 2027-01-01): faster than the original at drawing and scrolling, measured with the same stack in OXT-Beyond.
- `cache controls` (a copy for each record) is the wrong way here: it is kept as a setting, and only the rows in view have copies.

### Step 2, built and measured (2027-01-01)

- The Drum Grid opens with its scripts unchanged, shows its measures, adds, deletes, duplicates, and flips them with the slide in the grid's rect only, and its steps are set by clicking and by dragging, tied notes joined. Three other generations of the sequencer work too, past their check for "macOS 10.9 or higher", which tests one character of the version and refuses 15.8.5.
- In the page, from the click to the drawn change: a flip 80 to 115 ms, of which the engine takes under 1 and the drawing about 20; a step of scrolling took the page 6 to 8 ms, which left out the engine's share (see below).

### Compared with the original (2027-01-01)

The same copy of the Drum Grid, two measures in view, 60 steps of `dgVScroll` by 5 pixels with `wait 5 milliseconds with messages` after each.

| A step, with its pause | |
|---|---|
| DataGrid 2 in OXT-Beyond, its window in view | 16.7 ms |
| libreXTalk in headless Chrome, before | 59 ms, 53 of it work |
| libreXTalk in headless Chrome, now | 13.4 ms, 6.8 of it work |

Choosing the other measure and `RefreshList`, 60 times each with the same pause. The original's own work is 11.3 and 11.6 ms; with the pause, as a step of scrolling has it, that makes about 17.

| | Choosing | Refreshing |
|---|---|---|
| DataGrid 2 in OXT-Beyond | about 17 ms | about 17 ms |
| libreXTalk in headless Chrome, before | 67 ms or more | 68 ms or more |
| libreXTalk in headless Chrome, now | 13.6 ms | 16.3 ms |

- **Choosing and refreshing (BKD-14 to BKD-16):** a script local written in the grid, a row's color, and a group shown in it each had the whole card described again; the page drew the window again for a graphic with a gradient; and each of a row's 384 buttons was looked for by name in a new list.
- **The cause (BKD-12):** each row was given the `dgHilite` it had, which counted as a change to a group, so the engine described the whole card again at every step: 36 ms of the 53, now 2.5.
- **The page (BKD-13)** described every part several times for each redraw; it now keeps the description of a part that is the same object: 10 ms, now under 5.
- Ours draws to no real screen there, so the Mac app may differ.

Observed in OXT-Beyond, in a copy of the stack: rows are as high as the template (262), not the `row height` setting (220); choosing a line from a script scrolls to it and sends no `selectionChanged`; `dgText` of a form is a line a record, its keys sorted, `dgText[true]` with the keys first; the grid's scrollbar is drawn above the controls in front of it.

### Step 3, tables: observed and planned (2027-01-01)

Observed in OXT-Beyond, in a new table of three columns and three records (its properties, controls, and results only):

- `dgText` fills columns named before in `dgProp["columns"]`; with no columns it does nothing. `dgText[true]` gives the names as its first line.
- The header is 19 high, rows 21, columns 100 wide (at least 40, at most 1000), text left. Rows alternate in color to the bottom of the grid, and a divider follows each column. The vertical bar is 15 wide.
- The text takes the system's dark mode while the rows stay white, so it can't be read: ours takes both from the theme.
- `dgColumnWidth`, `dgColumnLabel`, `dgColumnAlignment`, `dgColumnVisible`, `dgColumnSortType`, `dgColumnSortDirection`, `dgColumnIsResizable`, `dgColumnMinWidth`, and `dgColumnMaxWidth` are kept in `dgProps["column properties"][column]` as `width`, `label`, and so on. An unset label is empty and the name shows.
- Setting `sort by column`, or the direction of the column sorted by, sorts the records at once, ignoring case. The chosen line follows its record. `AddData` puts a record last and doesn't sort again; `SortDataByKey` sorts and leaves `sort by column` as it was.
- `dgText` and `dgProp["columns"]` keep a hidden column; `dgFormattedWidth` leaves it out.

Plan, each step tested with scripts first:

1. **DGR-10, columns:** the column properties above, `dgText` into columns, a header, and rows of one locked field for each column, placed with their alignment; rows only for what is in view, as in forms.
2. **DGR-11, sorting:** by setting, by `SortDataByKey` and `SortByColumn`, and by clicking a header, with its arrow.
3. **DGR-12, column templates:** a control of the row template named as the column, filled by its own `FillInData`; the default column otherwise.
4. **DGR-13, widths by dragging** a header's edge, within the column's limits.
5. **DGR-14, editing cells:** a double-click, `EditCell`, Tab and Return, and `CloseFieldEditor`.
6. Import tables live, with columns or without (DGR-24, 2027-01-02); GRD-1's table field stays for forms whose template isn't in the file, and a note names the missing stack.
   Of 91 grids in 87 files of the maintainer's, 84 were live before this; 5 of the others were tables with no columns, and 2 the same form, in an IDE's plugin, without its template.

## 5. To watch in OXT-Beyond

- The order and number of `FillInData`, `LayoutControl`, and `dgHilite` when a grid opens, scrolls, is resized, and is selected in.
- What `selectionChanged` carries, and what reaches a row before the grid's own handling of a click.
- `dgText` and `dgNumberOfRecords` of a form after a line is deleted (a comment in the sample calls `dgNumberOfLines` inaccurate then).
- What `dgFocus` does to the keys.
- Whether `dgData` keeps its numbers after a row is dragged, as a forum post says (ours are numbered by line). The three parameters of `EditModeReorderCompleted` are as taken here, by LiveCode's dictionary.
- In edit mode: how much room the rows make at their left, what rect `LayoutControl` gets, and whether the click that puts the action control away also chooses a row; and how far a swipe has to go, and what `enable swipe` is in a grid that never set it.
