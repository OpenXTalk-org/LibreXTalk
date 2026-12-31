---
name: svgXML
type: property
layer: object model
status: built
synonyms:
rules: DRW-3, DRW-4
compat:
platforms: all
---

# svgXML

An image's picture as SVG text.

## Syntax

```syntax
the svgXML of <image>
set the svgXML of <image> to <svg>
```

## Description

The SVG is drawn at the image's size, and the pixels, a PNG, become the image's `text`. That happens again each time the image's size changes. The program that shows the stack draws them, so the `text` is empty until the image has been shown at its new size.

An image has one picture: setting its `text` to a picture file's data empties the `svgXML`. Painting in the image, once painting is built, will empty it too, keeping the pixels (planned, PNT-3). Text that isn't SVG is an error. Applies to: images.

OpenXTalk has no such property. A stack saved in its format (`.oxtstack`) keeps the drawing as a custom property of the image named `svgXML`, which is the drawing again when libreXTalk opens the file (OXT-36); an image never shown has no pixels, so in OpenXTalk it is empty until a script sets its `text` to `drawingSvgCompile(the svgXML of image "Dot")`. An image there with a custom property `svgXML` of its own opens here with that drawing.

## Examples

```xtalk
create image "Dot"
set the svgXML of image "Dot" to "<svg viewBox='0 0 10 10'><circle cx='5' cy='5' r='4'/></svg>"
put char 1 to 4 of the svgXML of image "Dot"
```

```output
<svg
```

## Related

[`text`](text.property.md), [`drawingSvgCompile`](drawingSvgCompile.function.md)
