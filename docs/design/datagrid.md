# DataGrid stand-in (design draft)

Status: draft, 2027-01-01. The maintainer asked for another look at a full stand-in for DataGrid 2; this would replace the decision of 2026-12-10 to import a grid's data only (GRD-1), which stays as the fallback.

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
4. **A new grid** in the Tools palette, with its templates substack, and its settings in the Inspector.
5. **DataGrid 2:** swiping, edit mode, reordering by dragging, and animation.

### Step 1, measured (2027-01-01, the maintainer's Mac)

- **The engine alone** (`xt`, optimized, the Drum Grid's own template and a record of its data): copying the row's 391 controls 6 to 7 ms, filling its 384 steps with the template's loop 10 ms, moving it under 1 ms, deleting it 21 ms.
- **The page** (headless Chrome, 384 plain buttons sharing a behavior, no icons), from the click to the drawn change: one row filled again about 50 ms, moved 5 pixels 42 to 49 ms, a second copy made and filled 87 ms.
- **Every row on the card slows every change**, by about 40 ms each: with four rows a 5-pixel move takes 155 ms. Of that, 100 ms is the engine describing the whole card again, and about 40 the page comparing and drawing it.
- So a new measure meets the goal, and smooth scrolling doesn't, with even one row. Before the grid, the engine should keep the description of a part that hasn't changed, and the page should skip a group whose description is the same; that would help every card with many controls.
- **Done (BKD-5):** the front card's parts were described, written, and read twice. Once is a third faster: one row moved in 28 ms, filled again in 33; with four rows, 95 and 102.
- **What is left** (1,536 buttons, native, optimized): 37 ms to describe them and 11 to write 4 MB, 2.6 KB a button, with no one costly place. So the next step is to skip, not to tune: the engine notes which objects changed since the page last asked, describes only those, and names the rest as unchanged, and the page keeps what it drew. A change to something others take their look from (a group, card, stack, theme, selection, or setting) describes everything again, so nothing stale is shown; tests compare each short answer with a full one.
- **Scrolling** should move one layer: a group's `vScroll`, not its `top`, which changes the rect of every part in it.
- **Goal** (maintainer, 2027-01-01): faster than the original at drawing and scrolling, measured with the same stack in OXT-Beyond.
- `cache controls` (a copy for each record) is the wrong way here: it is kept as a setting, and only the rows in view have copies.

## 5. To watch in OXT-Beyond

- The order and number of `FillInData`, `LayoutControl`, and `dgHilite` when a grid opens, scrolls, is resized, and is selected in.
- What `selectionChanged` carries, and what reaches a row before the grid's own handling of a click.
- `dgText` and `dgNumberOfRecords` of a form after a line is deleted (a comment in the sample calls `dgNumberOfLines` inaccurate then).
- What `dgFocus` does to the keys.
