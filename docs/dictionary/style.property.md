---
name: style
type: property
layer: object model
status: built
synonyms:
rules: BTN-4, BTN-6, BTN-7, TBL-2, PEN-1, SCB-1
compat: HyperCard, LiveCode
platforms: all
---

# style

How the control looks. Buttons: standard, transparent (no border, nothing behind it), opaque (filled, no border), rectangle, roundRect, shadow, oval, default (HyperCard's: a standard button with a heavy ring around it, as is drawn for a button whose [`default`](default.property.md) is true, BTN-6; only the default property makes Return press it), rectangle with [`threeD`](threeD.property.md) (beveled, BTN-7), checkbox, radioButton, menu; a style that isn't known is drawn as standard (BTN-4). Fields: standard, or table (TBL-2): grid lines ([`hGrid`](hGrid.property.md) and vGrid), no wrapping, and a column every 75 pixels if it had no [`tabStops`](tabStops.property.md); its [`colNames`](colNames.property.md) make a header row. Graphics: rectangle, roundRect, oval, line, polygon (closed, filled with its backColor), curve (smooth through its [`points`](points.property.md)), and regular (a regular polygon of [`polySides`](polySides.property.md) sides). The templateGraphic's style may be `path`, which makes the graphic tool the pen tool, drawing an SVG path point by point (PEN-1); the graphic it makes reads as a polygon. Scrollbars (SCB-1): `scrollbar` (the standard one, with a long thumb), `scale` (a slider, a round thumb on a thin track), or `progress` (a filled bar with no thumb, which only a script moves). Applies to: buttons, fields, graphics, scrollbars.

## Syntax

```syntax
the style of <object>
set the style of <object> to <value>
```

## Examples

```xtalk
create button "B"
set the style of button "B" to "checkbox"
put the style of button "B"
```

```output
checkbox
```
