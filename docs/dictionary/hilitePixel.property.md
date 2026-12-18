---
name: hilitePixel
type: property
layer: object model
status: built
synonyms: thirdPixel
rules: CLR-7
compat: LiveCode
platforms: all
---

# hilitePixel

The [`hiliteColor`](hiliteColor.property.md) as one number: red × 65536 + green × 256 + blue. Empty when the object doesn't set the color itself. Applies to: every object that has colors.

## Syntax

```syntax
the hilitePixel of <object>
set the hilitePixel of <object> to <number>
```

## Description

Setting it to a whole number from 0 to 16777215 sets the `hiliteColor` to that color's `red,green,blue`; setting it to empty makes the color inherit again. A color set by name gives its number, so the number tells which names are the same color.

OpenXTalk's dictionary describes these numbers as places in a color table, for screens of 256 colors or fewer. On today's screens OpenXTalk gives the color itself as a number, as here (observed in OXT-Beyond, 2026-12-17).

## Examples

```xtalk
create graphic "G"
set the hiliteColor of graphic "G" to "navy"
put the hilitePixel of graphic "G"
set the hilitePixel of graphic "G" to 16711680
put the hiliteColor of graphic "G"
```

```output
128
255,0,0
```
