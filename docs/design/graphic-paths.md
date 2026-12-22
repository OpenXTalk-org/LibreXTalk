# Graphic points and SVG paths (design)

Status: **agreed, 2026-12-05** (maintainer). Steps 1 and 2 are built.
A graphic can hold `the points`, as in LiveCode, or an SVG path, `the SVGPath`, for real curves.
A graphic with a path can stand in for OpenXTalk's SVG Path widget and other widgets that draw vector shapes.
`editMode` puts handles on either, and curved points get Bézier handlebars.

## 1. What the person sees

- `set the editMode of graphic "Star" to "polygon"` shows a small square handle at each point, in Browse or Edit. Dragging one moves that point.
- On a graphic with a path, each point of the path has a handle. A curved point also has its control points, each joined to it by a thin line: its handlebars.
- Dragging a point moves its handlebars with it. Dragging a handlebar's end changes the curve.
- `set the editMode of graphic "Star" to "none"` takes the handles away.

## 2. Decisions

- **A path keeps its own numbers** (maintainer, 2026-12-05): it is stretched to fill the graphic's rect, as an SVG `viewBox` is, or the SVG Path widget's `iconPath`. Moving or resizing the graphic never rewrites the path's text, and a path copied from an SVG file works as it is.
- **The last one set wins** (maintainer, 2026-12-05): setting `the SVGPath` empties `the points`, and setting `the points` empties `the SVGPath`. Setting either to empty empties only itself. An IDE may later warn before data is replaced.
- **Points turn into a path, not back** (maintainer, 2026-12-05): a path is made from the same points (GRC-7), but points can't hold curves.
- **Handles move only what they hold:** a point's handle moves that point (and, on a path, its handlebars). Messages: none, as nothing was seen to be sent when a point moved in OXT (section 5).

## 3. Rules

| Rule | What |
|---|---|
| EDM-12 | `the editMode` of a graphic is `none` (at first), `polygon`, `strokeGradient`, or `fillGradient`, as in LiveCode. `polygon` shows a handle at each of `the points`, whatever the tool, and the handles take the press instead of the graphic. Dragging one moves that point; on release the points are set (the rect fits them, GRC-2), and `undo` takes it back (EDM-10). The gradient modes are kept but show nothing: graphics have no gradients yet. |
| GRC-3 | `the SVGPath` of a graphic is the path data of SVG, what goes between the quotes of `d="..."`. It keeps its own numbers: the box around the path (its curves included) is stretched to fill the graphic's rect, less half the line on each side. It reads back as it was set. A path SVG can't read is an error that says where. |
| GRC-4 | Setting `the SVGPath` to something empties `the points`, and setting `the points` empties `the SVGPath`. The graphic is drawn from whichever it has, whatever its style. |
| GRC-5 | A path is drawn with the graphic's foreColor and lineSize (the line's width stays in pixels when the path is stretched), and filled with its backColor if it sets one. `the fillRule` (`nonzero`, `evenodd`, or `none`, as in LiveCode) decides what is inside where pieces overlap. |
| GRC-7 | `the effective SVGPath` of a graphic is its SVGPath, or one made from its points in the same numbers: each piece (after an empty line) starts with `M`, a line joins its points with `L`, a polygon closes with `Z`, and a curve passes through them as it is drawn. So `set the SVGPath of g to the effective SVGPath of g` turns points into a path without moving the shape: a path is drawn inside the rect less half the line, the room points leave (GRC-2). There is no way back: points can't hold curves, so setting the SVGPath leaves the points empty (maintainer, 2026-12-05). Rectangles, ovals, and the other styles without points give empty. |
| GRC-8 | A path with a `lineSize` of 0 is filled with its effective foreColor unless the graphic sets a backColor, and `maintainAspectRatio` draws it as large as fits, in the middle. Made for `svgIcon` (`docs/design/widget-stand-ins.md`). |
| GRC-9 | `flipped`, then `angle`, turn a path before it is fitted to the rect (`docs/design/widget-stand-ins.md`). |
| GRC-10 | Angles as LiveCode keeps them: `angle` and `startAngle` 0 to 359, `arcAngle` 0 to 360 (360 at first); an oval's `startAngle` is its `angle`. A regular polygon's first corner is at 3 o'clock, turned clockwise by the angle. An oval with an `arcAngle` under 360 is an arc counterclockwise from its angle, or, with a backColor, a wedge whose edges go to the middle. Observed in OpenXTalk Beyond, 2026-12-05. |
| GRC-6 | With `editMode` `polygon`, a path has a handle at the end of each segment. A cubic curve (`C`) shows its two control points, each joined by a handlebar to the point it belongs to (the first to where the curve starts, the second to where it ends); `S` shows only its second, since its first mirrors the curve before; a quadratic one (`Q`) shows its one control point, joined to both ends. `T` and arcs (`A`) have only their ends. Control points are round, points square. While a handle is dragged the engine works out the path, and the page draws it (changing nothing until release). Undo and redo take back the path and the rect together. Built 2026-12-05. Dragging a point moves the control points joined to it as well. On release the path is written again: each command keeps its letter, and relative ones stay relative. The path's box then follows the change, at the same scale, so the rest of the shape doesn't move. |
| GRC-11 | With `editMode` `polygon`, Option-double-clicking (Alt-double-clicking) a point switches it between straight and curved; a plain double-click changes nothing (maintainer, 2026-12-05). A straight point gets two control points on the line from the point before it to the point after it, a sixth of that line's length each side, so the curve passes through it smoothly; the segments next to it become cubic curves (`C`), each keeping its case. A closed piece's start counts as one point, and the line the `Z` draws becomes a curve when it reaches a curved point. Option-double-clicked again, the control points go back onto the point, and a curve whose control points are both on its own ends is a line again. A graphic with points keeps them, however its points are moved, until a point is curved: points can't hold curves, so its points become a path drawn where they were (the effective SVGPath, GRC-7) and the points are empty. Points next to `S`, `Q`, `T`, or arc segments aren't changed. Undo takes it back (maintainer, 2026-12-05). |
| GRC-12 | With `editMode` `polygon`, Option-double-click (Alt-double-click) on a graphic's line adds a point where the line passes nearest, within half the line's width and 4 pixels. A graphic with points gets it between the two points it was clicked between, rounded to whole pixels, and keeps its points; a polygon's line back to its first point counts. A path has its segment split there: a straight one into two lines, a cubic curve into two curves of the same shape. The topmost such graphic gets it. Undo takes it back (maintainer, 2026-12-05). |
| GRC-13 | The point an Option-double-click switched (GRC-11) is selected: its handle is filled. A third click on it, a click that doesn't move it, deselects it, as does a press anywhere else on the card; dragging it keeps it selected where it goes. Only the page keeps the selection (one point at a time), found again by its place on the card when the handles are drawn anew (maintainer, 2026-12-05). |
| GRC-14 | With Option (Alt) held, the cursor says what an Option-double-click will do: over a point, a corner-and-curve cursor (it will be switched, GRC-11); within half a graphic's line width and 4 pixels of its line, a pen with a plus (a point will be added, GRC-12). The cursors are our own drawings. The page measures the line as drawn, so it agrees with the engine, which measures the same reach (maintainer, 2026-12-05). |
| PEN-1 | The pen tool (maintainer, 2026-12-22): the graphic tool with the templateGraphic's style `path` (the Tools palette's Pen) draws a path point by point. A click puts a corner; a press dragged puts a smooth point, its handle ahead following the mouse and the one behind mirroring it; a segment that leaves or reaches a smooth point is a cubic curve (`C`), any other a line (`L`). A click on the first point closes the path (`Z`); a double-click, a click on the last point, or Return ends it open; Escape drops it; Command- or Option-click ends it and goes back to Edit, and choosing another tool keeps it as far as it got (TL-11). The graphic follows the mouse while it is drawn. The new graphic's SVGPath is the path in the card's coordinates, its rect the path's box with half the line on each side, so it shows where it was drawn (GRC-3); its style reads `polygon`, for scripts that know no paths. Its points can then be moved with editMode `polygon` (GRC-6). |
| PEN-2 | While the pen tool draws, the cursor over the card is OXTide's PenTool icon (the maintainer's outline pen), black with a white edge, its nib's tip the hot spot (maintainer, 2026-12-22). |

## 4. Building it

1. **Points** (EDM-12): the handles, dragging, and undo. The page shows the shape following the pointer; the engine sets the points on release.
2. **SVG paths** (GRC-3 to GRC-5, GRC-7): reading path data in the engine (`path.rs`: the commands, the box around them), the property, and drawing.
3. **Editing paths** (GRC-6): the handles and handlebars, and writing the path again. Built 2026-12-05: `path::handles`, `path::move_handle`, `path::Fit` (where the path's numbers are on the card, and back), and the view's `pathHandles`.
4. **Curving and adding points** (GRC-11 to GRC-14). Built 2026-12-05: `path::toggle_curve`, `path::add_point`, the edit events `Curve` and `AddPoint` (`"curve"` and `"addPoint"` from the page).

## 5. Observed in OXT

With scripts in OXT-Beyond, 2026-12-05:

- `editMode` can be set while the Browse tool is chosen, and `none` turns it off.
- A scripted drag that started on a corner of a polygon in `polygon` mode sent `mouseDown` to the graphic and no `mouseUp`, and didn't move the point: scripted drags may not reach the handles, so what a real drag sends is still to be seen.
- The SVG Path widget's own properties (`iconPath` and the rest) are not in `the properties` of the widget, nor in OXT-Beyond's Dictionary.

## 6. Later

- Removing points.
- **Known issue (GRC-12, maintainer 2026-12-05: left for now):** in CI's headless Chrome, the first click on a button after an Option-double-click on a line was lost twice (the point itself was added), when no button had been clicked on the page before. A button clicked first didn't help: on #221 the click after the Option-double-click was lost all the same, so it comes and goes. The test in `web/browser.test.mjs` reads the handles instead of clicking a button afterwards; the cause is still unknown. Look at the page's catch of the release's click in `addPointsOnLines` (`web/backend.mjs`) first.
- Turning an SVG file's shapes, and rectangles and ovals, into paths.
- Gradients, and the `strokeGradient` and `fillGradient` modes.
