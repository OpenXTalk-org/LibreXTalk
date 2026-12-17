---
name: strokeGradient
type: property
layer: object model
status: built
synonyms:
rules: GRD-1, GRD-2, GRD-3, GRD-4, GRD-5, GRD-6
compat: LiveCode, OpenXTalk
platforms: all
---

# strokeGradient

The gradient a graphic's line is drawn with. Applies to: graphics.

## Syntax

```syntax
the strokeGradient of <object>
the strokeGradient[<key>] of <object>
set the strokeGradient[<key>] of <object> to <value>
set the strokeGradient of <object> to empty
```

## Description

An array of settings: `type` (linear, radial, conical, diamond, spiral, xy, or sqrtxy), `ramp` (stops, one a line: position from 0 to 1, red, green, blue, and an alpha from 0 to 255 if not opaque), `from`, `to`, and `via` (points of the card: where the ramp starts, where it ends, and a third point that sets its other axis, which stretches and shears it), `repeat` (1 to 255), `mirror` (every other repeat reversed), `wrap` (repeated past its ends, which otherwise keep the end colors), and `quality` (normal or good). Setting any key gives the gradient all of them, as OpenXTalk does (GRD-2): a linear ramp from white to transparent black, from the middle of the object to seven eighths across, via seven eighths down. Stops are written with five decimals (GRD-3). The points move and stretch with the object (GRD-4). Setting the whole gradient to empty takes it away.

A graphic's [`foreGradient`](foreGradient.property.md) is its strokeGradient. The web page draws it in place of the line's color (GRD-5). Stacks from OpenXTalk keep their gradients (GRD-6).

## Examples

```xtalk
create graphic "G"
set the strokeGradient["ramp"] of graphic "G" to "0,255,0,0" & return & "1,0,0,255"
put line 2 of the strokeGradient["ramp"] of graphic "G"
```

```output
1.00000,0,0,255
```

## Related

[`fillGradient`](fillGradient.property.md), [`foreGradient`](foreGradient.property.md)
