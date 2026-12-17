---
name: fillGradient
type: property
layer: object model
status: built
synonyms:
rules: GRD-1, GRD-2, GRD-3, GRD-4, GRD-5, GRD-6, GRD-8, GSW-1
compat: LiveCode, OpenXTalk
platforms: all
---

# fillGradient

The gradient that fills a graphic. Applies to: graphics.

## Syntax

```syntax
the fillGradient of <object>
the fillGradient[<key>] of <object>
set the fillGradient[<key>] of <object> to <value>
set the fillGradient of <object> to empty
```

## Description

An array of settings: `type` (linear, radial, conical, diamond, spiral, xy, or sqrtxy), `ramp` (stops, one a line: position from 0 to 1, red, green, blue, and an alpha from 0 to 255 if not opaque), `from`, `to`, and `via` (points of the card: where the ramp starts, where it ends, and a third point that sets its other axis, which stretches and shears it), `repeat` (1 to 255), `mirror` (every other repeat reversed), `wrap` (repeated past its ends, which otherwise keep the end colors), and `quality` (normal or good). Setting any key gives the gradient all of them, as OpenXTalk does (GRD-2): a linear ramp from white to transparent black, from the middle of the object to seven eighths across, via seven eighths down. Stops are written with five decimals (GRD-3). The points move and stretch with the object (GRD-4). Setting the whole gradient to empty takes it away.

A graphic's [`backGradient`](backGradient.property.md) is its fillGradient. Only a graphic has one: a button's fillGradient is an error, as in OpenXTalk; other objects have a `backGradient`. The web page draws it in place of the graphic's fill color (GRD-5). Stacks from OpenXTalk keep their gradients (GRD-6).

Set on the templateGraphic, a gradient goes to every graphic made after, placed in its rect (GRD-8). The Tools palette's gradient swatches set it so (GSW-1).

## Examples

```xtalk
create graphic "G"
set the rect of graphic "G" to 0,0,100,100
set the fillGradient["type"] of graphic "G" to "radial"
put the fillGradient["to"] of graphic "G"
```

```output
88,50
```

## Related

[`strokeGradient`](strokeGradient.property.md), [`backGradient`](backGradient.property.md)
