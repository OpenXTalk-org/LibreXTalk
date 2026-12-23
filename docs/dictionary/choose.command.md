---
name: choose
type: command
layer: engine
status: partial
synonyms: tool
rules: TL-1 to TL-4, TL-7, EDM-1 to EDM-11, PNT-8, PNT-17
compat: HyperCard, MetaCard, LiveCode
platforms: all
---

# choose

Chooses a tool, as HyperCard and LiveCode scripts do: `choose browse tool`, `choose pointer tool`. `the tool` gives the current one, and can be set.

## Syntax

```syntax
choose <name> tool
choose (<expression>) tool
set the tool to <name>
```

## Description

With the pointer tool, the mouse selects controls instead of using them: click one, Shift-click more, or drag a box around them. Drag what is selected to move it, or a handle to resize it (with Shift, in proportion); the arrow keys move it by a pixel, and Delete deletes it. `undo` takes these back. Palettes and dialogs still work as usual.

With an object tool (`button`, `field`, `scrollbar`, `graphic`, `image`, or `player`), the mouse draws a new control, as in MetaCard and OpenXTalk (TL-3): press on the card and drag out its rect, or click for one of the kind's own size (a button 102 by 22, a field 250 by 56, a player 155 by 118; others 1 by 1). With the `graphic` tool, the `style` of the `templateGraphic` decides the shape, and a line goes from where the drag began to where it ended. A press that starts on a control selects it instead. The kind's template comes first, the corners snap to the grid, the new control gets `newButton` (`newField`, and so on) and is selected, and the tool stays, to draw another. While it is selected, Delete deletes it and the arrow keys move it, with the drawing tool still chosen (TL-9). `undo` takes it back. In the page's Tools palette, a click chooses a tool and a double-click on an object tool also puts one in the middle of the card (TL-4). Polygons drawn point by point and freehand curves aren't built yet. With the polygon style of the [`templateGraphic`](templateButton.object.md), click each corner, then double-click or press Return; a click on the first corner closes it, and Escape drops it. With the curve style, draw it by hand (TL-10). With either, Command-click (Control-click on Windows and Linux) or Option-click the card to go back to the pointer tool, or choose any other tool; a polygon still open is kept as far as it got (TL-11).

With a paint tool, the mouse paints (PNT-8): `pencil`, `brush`, `eraser`, and `spray` paint where it goes; `curve` draws a line [`the lineSize`](lineSize.property.md) thick where it goes, and closes and fills it when [`the filled`](filled.property.md) is true (PNT-19); `polygon` draws a side to each place you click, until a double click, Return, or a click on the first corner; Escape drops it (PNT-20); `select` chooses a box of an image's pixels, which you can drag, clear with the Delete key, or turn with [`flip`](flip.command.md) and [`rotate`](rotate.command.md) (PNT-21); `lasso` does the same in a shape you draw around them (PNT-22), as described below; `bucket` fills the touching area of one color under the press with [`the brushColor`](brush.property.md), and needs an image there (PNT-18); `line`, `rectangle`, `rounded rectangle`, `oval`, and `regular polygon` draw a shape from where it was pressed to where it is let go. A stroke paints in the image under the press, if its [`enablePainting`](brushMirrors.property.md) is true; with none there, the release makes a new image as large as the paint and 4 pixels more on every side (PNT-17). `drag` paints too, through every pixel on the way; with no image where it starts it makes one as large as the card, as OpenXTalk does. The settings are [`the brush`](brush.property.md) and the others, and the image's own `drawCentered`, `brushMultiples`, and `brushMirrors`. HyperCard's names `round rect`, `reg polygon`, and `spray can` choose OpenXTalk's `rounded rectangle`, `regular polygon`, and `spray`. `undo` takes a stroke back. The `text` tool isn't built yet. Choosing another tool sends `newTool`, and [`xtToolChanged`](xtToolChanged.message.md) for the IDE. A tool's name can be worked out in parentheses, as MetaCard's palette does: `choose (the short name of the target) tool`; "browse" and "browse tool" are the same (TL-2). Tools other than browse need user level 4.

The lasso (PNT-28): draw a loop around part of a picture, and when you let go it closes the loop with a straight line and snaps inward, as HyperCard's lasso does. White or clear space that no unbroken line of paint closes in is let go, so the selection hugs what is painted; white space closed in by paint stays with it. The selection keeps that shape, not a box: marching ants run around exactly the pixels chosen, holes included, and stay with them as you drag them, flip them, or turn them. Hold the Option key (Alt on Windows and Linux) while drawing to keep the whole loop, blank space too. A loop around only blank space chooses nothing. A script's `drag` gives only two points, so it can't draw a loop, but it moves what the lasso chose.

## Examples

```xtalk
choose pointer tool
put the tool
```

```output
pointer tool
```

The lasso is a paint tool, so the card's buttons don't take clicks while it is chosen; going back to browse puts it down:

```xtalk
choose lasso tool
put the tool
choose browse tool
put the tool
```

```output
lasso tool
browse tool
```

## Related

[`newTool`](newTool.message.md)
