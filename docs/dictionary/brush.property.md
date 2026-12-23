---
name: brush
type: property
layer: engine
status: partial
synonyms: brushColor, penColor, eraser, spray, centered, multiple, multiSpace, brushPattern, penPattern, brushHardness, brushSpacing, brushOpacity, penPat
rules: PNT-4, PNT-5, PNT-12, PNT-23, PNT-25, PNT-26, PNT-27, PIC-1, PIC-2, SYN-5
compat: HyperCard, MetaCard, LiveCode, OpenXTalk, libreXTalk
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
| `brush` | 8 | a built-in brush, 1 to 36, or an image's id |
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
| `brushHardness` | 100 | a whole number from 0 to 100: how hard a round brush's or eraser's edge is (libreXTalk's) |
| `brushSpacing` | 25 | a whole number from 1 to 200: the distance between dabs, as a percent of the brush's width (libreXTalk's) |
| `brushOpacity` | 100 | a whole number from 0 to 100: how opaque a whole stroke is (libreXTalk's) |
| `brushPattern`, `penPattern` | empty | an image's id, or empty |

The defaults are as observed in OpenXTalk (2026-12-09). Setting one to something it may not be is an error, and it stays as it was.

The pencil and lines and outlines paint the `penColor`; the brush, the spray, and the inside of filled shapes the `brushColor`. `centered` and `multiple` are HyperCard's Draw Centered and Draw Multiple, for every image; an image's own [`drawCentered` and `brushMultiples`](brushMirrors.property.md) turn them on for it alone. `multiSpace` is HyperCard's: with Draw Multiple, a shape is left each time the mouse has moved that many pixels (PNT-5). OpenXTalk keeps `multiSpace` but its tools draw one shape.

Brushes 1 to 36 are MetaCard's (PNT-23), the ones OpenXTalk numbers the same way: squares, circles, slanted and upright lines, and patterns of dots. The whole shape is painted, in the `brushColor`, whatever the colors of its picture, and the pointer is the shape while the tool is in use. The brush (8) is a small circle, the eraser (2) a square, and the spray (34) scattered dots, turned at each place so they leave no stripes.

An image's id makes that image the brush: every pixel that isn't clear paints, about the image's middle, or about its `hotSpot` if that is set. It may be up to 256 pixels across. The numbers 1 to 36 are always the built-in brushes, so an image made early in a stack, whose id is that low, can't be a brush.

**Soft brushes (PNT-25, libreXTalk's own):** `brushHardness` below 100 softens the edge of a round brush (MetaCard's 5 to 8) and of a round eraser. A brush counts as round by its pixels: a dot at least 7 pixels across, so an image that is a dot is softened too. Each dab is a circle of the brush's size, whole to `brushHardness` percent of its radius and fading in a straight line to clear at the edge, laid over the pixels with the `brushColor` (the eraser takes that part of the pixel's opacity away). A dab is stamped at the start and then every `brushSpacing` percent of the brush's width (a quarter, by default), at least a pixel. 100, the default, is the whole-pixel edge brushes have always had; 0 fades from the middle. Square, slanted, and dotted brushes, an image that isn't a dot, the pencil, and the spray stay hard.

**Spacing and opacity (PNT-26, PNT-27, libreXTalk's own, 2026-12-23):** `brushSpacing` is how far apart dabs are along a stroke, as a percent of the brush's width: 100 has them just touching, 200 leaves gaps. A hard brush at 25 or less is stamped at every pixel, as it always has been, so it looks the same until the spacing is wider. `brushOpacity` is how opaque a whole stroke is: the stroke is gathered first and laid over the picture once, so it never gets darker where it crosses itself. It applies to the brush, the eraser (which takes away that much), the pencil, and the spray; lines and shapes stay solid.

The IDE's Brush Settings palette (Tools menu, or a double-click on BRUSH # in the Tools palette) sets these three with sliders and shows a stroke painted with them (TL-24).

MetaCard's brushes are in a picture pack beside the engine, and a standalone carries those its stack uses (PIC-1, PIC-2). Without the pack, libreXTalk's own shapes are used (PNT-12). An id that is no image paints as the tool's default brush.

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
