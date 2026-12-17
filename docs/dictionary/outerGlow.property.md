---
name: outerGlow
type: property
layer: object model
status: built
synonyms:
rules: FX-1, FX-2, FX-3, FX-4, FX-5
compat: LiveCode, OpenXTalk
platforms: all
---

# outerGlow

A glow around a control's outline. Applies to: every control.

## Syntax

```syntax
the outerGlow of <object>
the outerGlow[<key>] of <object>
set the outerGlow[<key>] of <object> to <value>
set the outerGlow of <object> to empty
```

## Description

An array of settings: color, opacity, size, spread, range, blendMode, filter. Setting any one key gives the effect all of them, at OpenXTalk's defaults (FX-2): color 0,0,0, opacity 191 (0 to 255), size 5, spread 0, blendMode `normal`, filter `box3pass`. Numbers outside their range are brought within it. The color reads back as red,green,blue numbers, whatever form it was set in (FX-3). Setting the whole effect to empty takes it away.

With a spread of 255 the glow is a solid ring as wide as its size.

The web page draws the effect on the control's own pixels, so it follows an oval's or a picture's outline (FX-4); the filter kind and a glow's range don't change the drawing yet. Stacks from OpenXTalk keep their effects (FX-5).

## Examples

```xtalk
create button "B"
set the outerGlow["color"] of button "B" to "red"
put the outerGlow["color"] of button "B"
```

```output
255,0,0
```

## Related

[`dropShadow`](dropShadow.property.md), [`innerShadow`](innerShadow.property.md), [`innerGlow`](innerGlow.property.md), [`colorOverlay`](colorOverlay.property.md)
