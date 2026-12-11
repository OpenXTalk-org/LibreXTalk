---
name: brushMirrors
type: property
layer: object model
status: built
synonyms: brushMultiples, drawCentered, enablePainting
rules: PNT-1, PNT-5, PNT-6, PNT-7
compat: HyperCard, OpenXTalk
platforms: all
---

# brushMirrors

An image's own ways of painting: mirrors that paint each stroke again, shapes repeated as the mouse moves, and shapes drawn from their center.

## Syntax

```syntax
set the brushMirrors of <image> to <number>
set the brushMultiples of <image> to {true | false}
set the drawCentered of <image> to {true | false}
set the enablePainting of <image> to {true | false}
```

## Description

`brushMirrors` (PNT-6), 0 to 8, is how many mirrors go through the middle of the image: lines that each paint the pencil's, brush's, eraser's, or spray's stroke again, reflected, as in a kaleidoscope. The first mirror runs straight down, and the others are turned evenly from it, so a stroke is painted twice for each mirror: 1 mirrors left and right, 2 also top and bottom, 4 the diagonals too (8 strokes, as MacPaint's Brush Mirrors could), and 8 makes 16. 0, the default, paints the stroke alone. Anything else is an error.

`brushMultiples` (PNT-5) is HyperCard's Draw Multiple for this image: the line, rectangle, rounded rectangle, oval, and regular polygon tools leave a shape each time the mouse has moved [`the multiSpace`](brush.property.md) pixels, all from where the drag began. `drawCentered` (PNT-7) is HyperCard's Draw Centered: those shapes are drawn out from where the drag began. Each is on when either the image's or HyperCard's global [`the multiple`](brush.property.md) or `the centered` is true. The regular polygon is always drawn from its center.

`enablePainting` (PNT-1), true at first, says whether the paint tools paint in the image.

HyperCard had Draw Multiple and Draw Centered from its first version, in the Options menu; MacPaint had Brush Mirrors. OpenXTalk keeps `the multiple` and `the centered` but doesn't use them.

## Examples

```xtalk
create image "Snow"
set the rect of image "Snow" to 0,0,20,20
set the brushMirrors of image "Snow" to 4
choose pencil tool
drag from 3,8 to 3,8
choose browse tool
put 0 into tDots
repeat for each byte b in the alphaData of image "Snow"
  if byteToNum(b) > 0 then add 1 to tDots
end repeat
put tDots
```

```output
8
```

## Related

[`brush`](brush.property.md), [`choose`](choose.command.md), [`imageData`](imageData.property.md)
