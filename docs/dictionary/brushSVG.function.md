---
name: brushSVG
type: function
layer: engine
status: built
synonyms:
rules: PNT-32
compat: libreXTalk
platforms: all
---

# brushSVG

Gives a brush's picture as SVG, to show it in a palette: MetaCard's brushes 1 to 36, libreXTalk's tonal brushes 210001 to 210012, or an image used as a brush.

## Syntax

```syntax
brushSVG(<brush number>)
brushSVG(<brush number>, <color>)
```

## Description

Each pixel the brush covers is drawn in the color (black if none is given), as covered as the brush covers it, so a tonal brush shows its texture. The picture is as large as the brush; an image shows it at the image's size. A number that is no brush gives empty. libreXTalk's own: the Tools palette's menu of shapes and the Tour's Brushes card draw the brushes with it, in the ink of their look.

## Examples

```xtalk
put brushSVG(210001, "white") contains "fill='rgb(255,255,255)'"
put brushSVG(99999) is empty
```

```output
true
true
```

## Related

[`brush`](brush.property.md), [`svgXML`](svgXML.property.md)
