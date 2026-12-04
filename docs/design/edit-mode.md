# Edit mode (design draft)

Status: **draft, 2026-12-04**, waiting for the maintainer.
This is step 1 of the new IDE: select, move, and resize controls with the mouse.
Later steps are the Tools palette, the property inspector with the Geometry pane, and the script editor.
Sources: OXT-Beyond's Dictionary (`choose`, `tool`, `newTool`, `cantSelect`, `cantModify`, `lockLocation`, `grid`, `gridSize`, `selectionMode`, `selectGroupedControls`, `moveControl`, `resizeControl`, `editMode`, `points`).

## 1. What the person sees

- A small **Tools palette** with two buttons, Browse and Edit. Browse uses the stack; Edit changes it.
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

## 3. The main decision: the engine does the editing

The backend draws the handles and reports the pointer. The engine decides what a press, drag, or release does.

- **Why:** every backend gets edit mode, and `cargo test` can check it without a browser. It is the rule we already have: backends draw and report.
- **Cost:** the card is drawn again as a control is dragged. The page does this at most once a frame. If big cards turn out slow, the page can move the dragged element itself and report at the end.
- **Not chosen:** doing it in the page is smoother, but each new backend would have to do it again. Doing it in xTalk handlers would be the easiest to change, but would run a script for each mouse move.

Scripts can still take part, through the messages and properties below.

## 4. Rules

| Rule | What |
|---|---|
| EDM-1 | `choose pointer tool` turns edit mode on for every editable window, and `choose browse tool` turns it off. `newTool` is sent to the object whose script chose. |
| EDM-2 | A window is editable when its mode is `toplevel` and its `cantModify` is false. Palettes and dialogs always browse, so the IDE's own palettes keep working. |
| EDM-3 | In edit mode a control gets no mouse, key, or field messages from the person, and players and web pages don't react. A control whose `cantSelect` is true, or whose group's or card's is, acts as in Browse. |
| EDM-4 | Selecting: click, Shift-click, and a dragged box, which follows `the selectionMode`. A click in a group selects the group, unless `the selectGroupedControls` is true. |
| EDM-5 | Moving: all selected controls move together. `moveControl` is sent to each after the release. |
| EDM-6 | Resizing with a handle. `resizeControl` is sent after the release. |
| EDM-7 | `the grid` and `the gridSize` (true and 2 at first) apply to the mouse, not to the arrow keys or scripts. |
| EDM-8 | `lockLocation` stops the mouse from moving or resizing a control. The arrow keys and scripts still can. |
| EDM-9 | A moved or resized control's geometry is worked out again (GEO-4). Otherwise it would jump back when the window is next resized. |
| EDM-10 | `undo` takes back the last move, resize, or delete made in edit mode. One step at first. |
| EDM-11 | The pointer tool needs user level 4 (Authoring), as in HyperCard. Everyone is at 6 unless a host lowers it. |
| EDM-12 | `set the editMode of <graphic> to polygon` shows a handle at each of `the points`, and dragging one changes them (maintainer, 2026-12-04). It doesn't depend on the tool: the handles work in Browse too, and take the place of the graphic's usual mouse messages. |

## 5. Building it

Each step is a pull request that works by itself.

1. **Select** (EDM-1 to EDM-4, EDM-11): the engine's part with tests, then the page's handles.
2. **Move** (EDM-5, EDM-7 to EDM-9), with the arrow keys.
3. **Resize** (EDM-6).
4. **Delete and undo** (EDM-10).
5. **Points** (EDM-12), with the handles of step 3.
6. **The Tools palette**, an ordinary stack (`web/tools.xtstack.html`) that people can change. The test page opens it from a button; standalones don't include it.

## 6. To observe in OXT first

- Which messages a control gets while the pointer tool is chosen. The Dictionary doesn't say; EDM-3 assumes none.
- What Shift and Option do while dragging or resizing.
- Whether `moveControl` goes to every selected control or only the one dragged.
- Whether `editMode` `polygon` also works on lines and curves, what turns it off, and whether a message is sent after a point moves. The Dictionary doesn't say.

## 7. Not in this step

Making new controls, alignment guides, copy and paste of controls, paint tools, and editing inside a group on its own (`editBackground`).

Also later:

- **The other values of `editMode`,** `fillgradient` and `strokegradient`: handles for a graphic's gradients.
- **SVG in graphics** (maintainer's idea, 2026-12-04): a graphic could take an SVG path, and so stand in for OpenXTalk's SVG Path widgets. Imported ones are gray boxes today (OXT-13), but keep their kind and saved state (OXT-7), so they could become such graphics. To design then: the property's name, and whether `editMode` edits a path's curves.
- **SVG in images, as LiveCode scripts write it** (maintainer, 2026-12-04): `set the text of image 1 to drawingSvgCompile(tSVG)`. LiveCode's images take its own compiled drawing format, which covers part of SVG. Ours take SVG itself (BIN-9), but only as binary data, so `drawingSvgCompile` could give its SVG back as binary data, and such scripts would run as they are. Pictures already compiled in imported stacks are a separate job: their format has to be worked out from observed output, never from the engine's source.
