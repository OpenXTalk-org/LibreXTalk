---
name: dropShadow
type: property
layer: object model
status: built
synonyms:
rules: FX-1, FX-2, FX-3, FX-4, FX-5
compat: LiveCode, OpenXTalk
platforms: all
---

# dropShadow

A shadow cast by a control, offset from it and blurred. Applies to: every control.

## Syntax

```syntax
the dropShadow of <object>
the dropShadow[<key>] of <object>
set the dropShadow[<key>] of <object> to <value>
set the dropShadow of <object> to empty
```

## Description

An array of settings: color, opacity, size, spread, distance, angle, blendMode, filter, knockout. Setting any one key gives the effect all of them, at OpenXTalk's defaults (FX-2): color 0,0,0, opacity 191 (0 to 255), size 5, spread 0, blendMode `normal`, filter `box3pass`. Numbers outside their range are brought within it. The color reads back as red,green,blue numbers, whatever form it was set in (FX-3). Setting the whole effect to empty takes it away.

Its angle is in degrees clockwise from the right: 0 casts the shadow to the right, 90 down (60 unless set). `knockout` true (the default) hides the shadow behind the control's see-through pixels.

The web page draws the effect on the control's own pixels, so it follows an oval's or a picture's outline (FX-4); the filter kind and a glow's range don't change the drawing yet. Stacks from OpenXTalk keep their effects (FX-5).

## Examples

```xtalk
create button "B"
set the dropShadow["distance"] of button "B" to 8
put the dropShadow["angle"] of button "B"
```

```output
60
```

## Related

[`innerShadow`](innerShadow.property.md), [`outerGlow`](outerGlow.property.md), [`innerGlow`](innerGlow.property.md), [`colorOverlay`](colorOverlay.property.md)
