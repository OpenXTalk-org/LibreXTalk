---
name: capStyle
type: property
layer: object model, backend
status: built
synonyms: roundEnds
rules: GRC-31
compat: LiveCode, OpenXTalk
platforms: all
---

# capStyle

How a graphic's lines and dashes end: round, butt, or square.

## Syntax

```syntax
the capStyle of <graphic>
set the capStyle of <graphic> to {round | butt | square}
the roundEnds of <graphic>
set the roundEnds of <graphic> to {true | false}
```

## Description

Round, as at first, ends a line in a half circle; square goes half the line's width past the end; butt stops there. `roundEnds` is the same said another way: true for round, and setting it to false gives butt. Applies to: graphics.

## Examples

```xtalk
create graphic "Bar"
set the style of graphic "Bar" to "line"
set the lineSize of graphic "Bar" to 8
set the roundEnds of graphic "Bar" to false
put the capStyle of graphic "Bar"
```

```output
butt
```

## Related

[`dashes`](dashes.property.md), [`joinStyle`](joinStyle.property.md), [`lineSize`](lineSize.property.md), [`graphic`](graphic.object.md)
