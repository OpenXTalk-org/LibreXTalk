---
name: dashes
type: property
layer: object model, backend
status: built
synonyms:
rules: GRC-31
compat: LiveCode, OpenXTalk
platforms: all
---

# dashes

The dashes a graphic's line is drawn with.

## Syntax

```syntax
the dashes of <graphic>
set the dashes of <graphic> to <length>[,<length>...]
```

## Description

Lengths in pixels: a dash, the space after it, the next dash, and so on, from the start again when they run out. One number is for dashes and spaces alike. Empty, as at first, is a solid line. With round or square ends, each dash is longer by the line's width, so short spaces close up: set the [`capStyle`](capStyle.property.md) to butt for exact lengths.

The paint tools don't use dashes yet. Applies to: graphics.

## Examples

```xtalk
create graphic "Path"
set the capStyle of graphic "Path" to "butt"
set the dashes of graphic "Path" to "10, 4"
put the dashes of graphic "Path"
```

```output
10,4
```

## Related

[`capStyle`](capStyle.property.md), [`lineSize`](lineSize.property.md), [`graphic`](graphic.object.md)
