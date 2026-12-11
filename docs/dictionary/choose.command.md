---
name: choose
type: command
layer: engine
status: partial
synonyms: tool
rules: TL-1 to TL-4, EDM-1 to EDM-11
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

With an object tool (`button`, `field`, `scrollbar`, `graphic`, `image`, or `player`), the mouse draws a new control, as in MetaCard and OpenXTalk (TL-3): press on the card and drag out its rect, or click for one of the kind's own size (a button 102 by 22, a field 250 by 56, a player 155 by 118; others 1 by 1). With the `graphic` tool, the `style` of the `templateGraphic` decides the shape, and a line goes from where the drag began to where it ended. A press that starts on a control selects it instead. The kind's template comes first, the corners snap to the grid, the new control gets `newButton` (`newField`, and so on) and is selected, and the tool stays, to draw another. `undo` takes it back. In the page's Tools palette, a click chooses a tool and a double-click on an object tool also puts one in the middle of the card (TL-4). The paint tools (`rectangle`, `brush`, and so on) are only remembered for now, as are the other tools; so are polygons drawn point by point and freehand curves. Choosing another tool sends `newTool`. A tool's name can be worked out in parentheses, as MetaCard's palette does: `choose (the short name of the target) tool`; "browse" and "browse tool" are the same (TL-2). Tools other than browse need user level 4.

## Examples

```xtalk
choose pointer tool
put the tool
```

```output
pointer tool
```

## Related

[`newTool`](newTool.message.md)
