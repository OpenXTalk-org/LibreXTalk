---
name: backgroundPixel
type: property
layer: object model
status: built
synonyms: backPixel, secondPixel
rules: CLR-7
compat: LiveCode
platforms: all
---

# backgroundPixel

The [`backColor`](backColor.property.md) as one number: red × 65536 + green × 256 + blue. Empty when the object doesn't set the color itself. Applies to: every object that has colors.

## Syntax

```syntax
the backgroundPixel of <object>
set the backgroundPixel of <object> to <number>
```

## Description

Setting it to a whole number from 0 to 16777215 sets the `backColor` to that color's `red,green,blue`; setting it to empty makes the color inherit again. A color set by name gives its number, so the number tells which names are the same color.

OpenXTalk's dictionary describes these numbers as places in a color table, for screens of 256 colors or fewer. On today's screens OpenXTalk gives the color itself as a number, as here (observed in OXT-Beyond, 2026-12-17).

## Examples

```xtalk
create graphic "G"
set the backColor of graphic "G" to "navy"
put the backgroundPixel of graphic "G"
set the backgroundPixel of graphic "G" to 16711680
put the backColor of graphic "G"
```

```output
128
255,0,0
```
