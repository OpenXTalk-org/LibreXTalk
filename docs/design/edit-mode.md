# Edit mode (design)

Status: **agreed, 2026-12-04** (maintainer). Steps 1 to 6 of section 5 are built (step 6, points, with `docs/design/graphic-paths.md`).
This is step 1 of the new IDE: select, move, and resize controls with the mouse.
Later steps are the Tools palette, the property inspector with the Geometry pane, and the script editor.
Sources: OXT-Beyond's Dictionary (`choose`, `tool`, `newTool`, `cantSelect`, `cantModify`, `lockLocation`, `grid`, `gridSize`, `selectionMode`, `selectGroupedControls`, `moveControl`, `resizeControl`, `editMode`, `points`).

## 1. What the person sees

- A small **Tools palette** with two buttons, Browse and Edit. Browse uses the stack; Edit changes it. (Since 2026-12-10 the page's palette is the maintainer's fuller one, with every tool: 07-object-model, EDM-1.)
- In Edit, a click selects a control and shows eight handles. Drag the control to move it, or a handle to resize it.
- Shift-click adds a control to the selection or takes it out. Dragging from an empty place selects what the dragged box touches.
- The arrow keys move the selection by one pixel. Delete removes it. Undo takes back the last change.

## 2. What exists already

| Built | Missing |
|---|---|
| `choose pointer tool` and `the tool`, only remembered (TL-1) | The tool changes what the mouse does |
| `select`, `the selectedObjects`, `selectedObjectChanged`, outlines on the page (SEL-8) | Selecting with the mouse, handles |
| User levels (ULV) | Levels that limit the tools |
| Palettes, menus, and geometry | The palette stack itself |

## 3. Who does what (decided, maintainer 2026-12-04)

The engine decides what a press, a drag, and a release do. While a control is dragged, the page only moves it on the screen, where the engine says it would go (`edit_preview`); on release, the engine sets its final place.

- **Why:** every backend gets edit mode, and `cargo test` can check what it does without a browser. Windows are already dragged this way.
- **Why not redraw during the drag:** the page builds its windows again whenever the view changes. That would be slow, and would remove the control from under the pointer. Scripts lose nothing, since `moveControl` is sent only at the end.
- **Cost:** each backend needs a small drag preview of its own. The grid and the other rules stay in the engine.

Scripts can still take part, through the messages and properties below.

## 4. Rules

| Rule | What |
|---|---|
| EDM-1 | `choose pointer tool` turns edit mode on for every editable window, and `choose browse tool` turns it off. `newTool` is sent to the object whose script chose. |
| EDM-2 | A window is editable when its mode is `toplevel` and its `cantModify` is false. Palettes and dialogs always browse, so the IDE's own palettes keep working. |
| EDM-3 | In edit mode a control gets no mouse, key, or field messages from the person, and players and web pages don't react. A control whose `cantSelect` is true, or whose group's or card's is, acts as in Browse. |
| EDM-4 | Selecting: click, Shift-click, and a dragged box, which follows `the selectionMode`. A click in a group selects the group, unless `the selectGroupedControls` is true. |
| EDM-5 | Moving: all selected controls move together. `moveControl` is sent after the release, to the one dragged. |
| EDM-6 | Resizing with a handle. Shift keeps the proportions. `resizeControl` is sent after the release. While the handle moves, the control is drawn again at its new size, as it will be after the release: text wraps again, shapes and their points stretch (as the engine stretches them, GRC-2), and a group shows its controls (maintainer, 2026-12-05). Nothing is set until the release; a player or browser is stretched instead. |
| EDM-7 | `the grid` and `the gridSize` (true and 2 at first) apply to the mouse, not to the arrow keys or scripts. |
| EDM-8 | `lockLocation` stops the mouse from moving or resizing a control. The arrow keys and scripts still can. |
| EDM-9 | The geometry of a moved or resized control, and of controls attached to it, is worked out again. Otherwise they would jump back when the window is next resized. The other controls keep theirs: `revCacheGeometry` (GEO-4) does the whole card, and would save the wrong distances for a control that is at a limit. |
| EDM-10 | Delete or Backspace deletes what is selected; each control gets `deleteButton`, `deleteField`, and so on first. `undo` takes back moves, resizes, arrow keys, and deletes made in edit mode, up to 100 steps, and `redo` makes them again (maintainer, 2026-12-04; OXT has one step, and its `redo` is reserved). A deleted control comes back with the same id, layer, and text on each card, so scripts that name it by id still work (`paste` gives new ids). |
| EDM-11 | The pointer tool needs user level 4 (Authoring), as in HyperCard. Everyone is at 6 unless a host lowers it. |
| EDM-12 | `set the editMode of <graphic> to polygon` shows a handle at each of `the points`, and dragging one changes them (maintainer, 2026-12-04). It doesn't depend on the tool: the handles work in Browse too, and take the place of the graphic's usual mouse messages. Designed in full, with SVG paths, in `docs/design/graphic-paths.md`. |
| EDM-13 | Option-click (Alt-click) selects a control even if it, its group, or its card can't be selected (`cantSelect`), so the controls that act as in Browse can still be reached with the mouse (maintainer, 2026-12-05). The control gets neither the press nor the click. Shift still adds to the selection. A stack that can't be modified is still left alone (EDM-2). |
| EDM-15 | Choosing the Browse tool deselects every object, and what the select tool or the lasso chose, whichever tool was in use, Browse included (maintainer, 2026-12-26). A graphic's editMode (points, a path, a gradient) stays until it is set to `none`, so its handles still work in Browse. |

## 5. Building it

Each step is a pull request that works by itself.

1. **The Tools palette**, with Browse and Edit: a small stack of our own (`web/tools.xtstack.html`) that people can change (decided, maintainer 2026-12-04). MetaCard's may take its place when its IDE runs here. The test page opens it from a button; standalones don't include it. It comes first so that there is always a way back to Browse: some imported stacks choose the pointer tool themselves.
2. **Select** (EDM-1 to EDM-4, EDM-11): the engine's part with tests, then the page's handles.
3. **Move** (EDM-5, EDM-7 to EDM-9), with the arrow keys.
4. **Resize** (EDM-6).
5. **Delete and undo** (EDM-10).
6. **Points** (EDM-12), with the handles of step 4.

## 6. Observed in OXT

With scripted drags in OXT-Beyond, 2026-12-04:

- No `mouseDown` or `mouseUp` while the pointer tool is chosen, and choosing Browse lets go of the selection.
- Dragging moves all that is selected, by the same amount, snapped for the one dragged. Only that one gets `moveControl`.
- A locked control stays, and the others still move, even when the locked one is dragged.
- An arrow key moves by one pixel, with no message.
- Shift while resizing keeps the proportions, and Option makes a square. Option while moving drags a copy. Option isn't built.
- Resizing didn't snap to the grid there, though the Dictionary says it does. Ours follows the Dictionary.

From OXT-Beyond's Dictionary: a second `undo` undoes the first there, and `redo` is reserved and not built. Here `undo` goes back step by step, and `redo` goes forward, as the maintainer asked (2026-12-04). Command-Z sends `undoKey`. The Tools palette has Undo and Redo buttons (maintainer, 2026-12-05).

Still to observe: whether `editMode` `polygon` also works on lines and curves, what turns it off, and whether a message is sent after a point moves. The Dictionary doesn't say.

## 7. Not in this step

Making new controls, alignment guides, copy and paste of controls, paint tools, and editing inside a group on its own (`editBackground`).

Also later:

- **The other values of `editMode`,** `fillgradient` and `strokegradient`: handles for a graphic's gradients.
- **SVG in graphics** (maintainer's idea, 2026-12-04): a graphic could take an SVG path, and so stand in for OpenXTalk's SVG Path widgets. Imported ones are gray boxes today (OXT-13), but keep their kind and saved state (OXT-7), so they could become such graphics. To design then: the property's name, and whether `editMode` edits a path's curves.
