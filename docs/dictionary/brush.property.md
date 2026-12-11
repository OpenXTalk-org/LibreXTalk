---
name: brush
type: property
layer: engine
status: partial
synonyms: brushColor, penColor, eraser, spray, centered, multiple, multiSpace, brushPattern, penPattern
rules: PNT-4, PNT-5, PNT-12
compat: HyperCard, MetaCard, LiveCode, OpenXTalk
platforms: all
---

# brush

The paint tools' settings: which brush, which colors, and how shapes are drawn. A tools palette sets them, and the paint tools use them.

## Syntax

```syntax
the brush
set the brush to <number>
the brushColor
the penColor
```

## Description

These belong to no object: they are the settings of the program. `the lineSize`, `the filled`, `the polySides`, and `the roundRadius` without `of` are settings too; with `of`, they are a graphic's own ([`lineSize`](lineSize.property.md)).

| setting | default | what it may be |
|---|---|---|
| `brush` | 8 | a built-in brush, 1 to 35, or an image's id |
| `brushColor` | 255,255,255 | a color |
| `penColor` | 0,0,0 | a color |
| `lineSize` | 1 | a number 0 or above |
| `eraser` | 2 | a built-in brush or an image's id |
| `spray` | 34 | a built-in brush or an image's id |
| `filled` | true | true or false |
| `polySides` | 4 | a whole number from 3 to 50 |
| `roundRadius` | 15 | a number 0 or above |
| `centered` | false | true or false |
| `multiple` | false | true or false |
| `multiSpace` | 1 | a whole number from 1 up: the pixels between Draw Multiple's copies |
| `brushPattern`, `penPattern` | empty | an image's id, or empty |

The defaults are as observed in OpenXTalk (2026-12-09). Setting one to something it may not be is an error, and it stays as it was.

The pencil and lines and outlines paint the `penColor`; the brush, the spray, and the inside of filled shapes the `brushColor`. `centered` and `multiple` are HyperCard's Draw Centered and Draw Multiple, for every image; an image's own [`drawCentered` and `brushMultiples`](brushMirrors.property.md) turn them on for it alone. `multiSpace` is HyperCard's: with Draw Multiple, a shape is left each time the mouse has moved that many pixels (PNT-5). OpenXTalk keeps `multiSpace` but its tools draw one shape.

The brushes are libreXTalk's own set (PNT-12), since HyperCard's and OpenXTalk's aren't ours to copy: 1 to 4 squares 8, 16, 24, and 32 pixels across; 5 to 12 circles 2, 4, 6, 8, 12, 16, 24, and 32 across; 13 to 16 squares 1, 2, 4, and 6; 17 to 22 lines from bottom left to top right, and 23 to 28 from top left, 4 to 32 long; 29 to 32 lines across, 4 to 32 long; 33 to 35 circles 20, 28, and 40 across. So the brush (8) is a circle 8 across, the eraser (2) a square of 16, and the spray (34) scatters dots over a circle 28 across. A brush that is an image's id isn't used yet: it paints as brush 8.

## Examples

```xtalk
set the brushColor to "red"
set the lineSize to 3
put the brushColor && the lineSize && the brush
```

```output
red 3 8
```

## Related

[`choose`](choose.command.md), [`lineSize`](lineSize.property.md)
