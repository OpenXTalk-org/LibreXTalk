---
name: hiliteGradient
type: property
layer: object model
status: built
synonyms:
rules: GRD-1, GRD-2, GRD-3, GRD-4, GRD-5
compat: libreXTalk
platforms: all
---

# hiliteGradient

A gradient for an object's hiliteColor, where a pattern could go. Applies to: every object with colors.

## Syntax

```syntax
the hiliteGradient of <object>
the hiliteGradient[<key>] of <object>
set the hiliteGradient[<key>] of <object> to <value>
set the hiliteGradient of <object> to empty
```

## Description

An array of settings: `type` (linear, radial, conical, diamond, spiral, xy, or sqrtxy), `ramp` (stops, one a line: position from 0 to 1, red, green, blue, and an alpha from 0 to 255 if not opaque), `from`, `to`, and `via` (points of the card: where the ramp starts, where it ends, and a third point that sets its other axis, which stretches and shears it), `repeat` (1 to 255), `mirror` (every other repeat reversed), `wrap` (repeated past its ends, which otherwise keep the end colors), and `quality` (normal or good). Setting any key gives the gradient all of them, as OpenXTalk does (GRD-2): a linear ramp from white to transparent black, from the middle of the object to seven eighths across, via seven eighths down. Stops are written with five decimals (GRD-3). The points move and stretch with the object (GRD-4). Setting the whole gradient to empty takes it away.

libreXTalk's own, beside the hiliteColor, as for every color slot (GRD-1); kept, and drawn later (GRD-5).

## Examples

```xtalk
create button "B"
set the hiliteGradient["type"] of button "B" to "diamond"
put the hiliteGradient["type"] of button "B"
```

```output
diamond
```

## Related

[`fillGradient`](fillGradient.property.md), [`hiliteColor`](hiliteColor.property.md)
