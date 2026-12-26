---
name: margins
type: property
layer: object model
status: built
synonyms:
rules: MRG-1, MRG-2, PRT-17, MSR-2
compat: LiveCode, OpenXTalk
platforms: all
---

# margins

The space kept inside a control's edges: 8 for a field, 4 for other controls, as in OpenXTalk. Applies to: every control.

## Syntax

```syntax
the margins of <object>
set the margins of <object> to <number>
set the margins of <object> to <left>,<top>,<right>,<bottom>
```

## Description

One number is for every side. When the sides differ, the margins are four numbers: left, top, right, and bottom; [`leftMargin`](leftMargin.property.md) and the others are one side each. They are whole numbers.

In a field and a button they are the room around the text; around what a group holds they are part of its rect, and of its `formattedRect`. A field's text is 4 pixels nearer its top and bottom than its margins say, as in OpenXTalk: with margins of 8 it is 8 pixels in and 4 down. A [`borderWidth`](borderWidth.property.md) over 2 moves the text in by the rest. For a small label without a border, `0,4,0,4` leaves no room around the text. Menu buttons keep their own spacing.

## Examples

```xtalk
create field "Notes"
create button "Go"
put the margins of field "Notes" && the margins of button "Go"
```

```output
8 4
```

## Related

[`formattedRect`](formattedRect.property.md)
