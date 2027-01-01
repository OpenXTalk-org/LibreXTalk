---
name: followColors
type: property
layer: object model, backend
status: built
helpers: xtIsLineArt
rules: TWO-1, TWO-2, TWO-3, TWO-4
compat: libreXTalk
platforms: all
---

# followColors

Whether a black and white picture is drawn in its object's own colors, so it suits a dark look as well as a light one.

## Syntax

```syntax
set the followColors of <image> to {true | false}
```

## Description

When it is true, the picture's black is drawn in the image's effective [`foreColor`](foreColor.property.md) and its white in the effective `backColor`. With no colors set those come from the look, so the picture turns with [`the stackAppearance`](stackAppearance.property.md). As a button's [`icon`](icon.property.md) it takes the button's colors; on a button that isn't opaque and has no `backColor`, its white is the color of what is under the button.

Only line art in pure black and pure white counts, in SVG or as pixels; clear parts stay clear, and smooth edges stay smooth. A picture with one gray, one color, or a gradient is drawn as it is, and so are a GIF that moves and a picture linked with `the filename`.

Only the drawing changes. `the text`, `the svgXML`, `the imageData`, `the colors` of the image, and [`export`](export.command.md) of its pixels give the picture's own black and white.

It is true from the start for black and white pictures you bring in with [`import paint`](import.command.md) or add to an Image Library, for the library's HyperCard icons, and for the black and white icons of a HyperCard stack. It is false for every other image, those in OpenXTalk and LiveCode stacks included, and for one a script makes, such as a QR code. Set it to false for a scan or a code that must stay black on white.

## Examples

```xtalk
create image "Arrow"
set the svgXML of image "Arrow" to "<svg viewBox='0 0 9 9'><path d='M0,0L9,4L0,9z'/></svg>"
set the followColors of image "Arrow" to true
set the foreColor of image "Arrow" to "red"
put the followColors of image "Arrow"
```

```output
true
```

## Related

[`foreColor`](foreColor.property.md), [`icon`](icon.property.md), [`import`](import.command.md)
