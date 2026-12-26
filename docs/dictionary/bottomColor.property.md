---
name: bottomColor
type: property
layer: object model
status: built
synonyms: bottomColour, sixthColor
rules: CLR-1 to CLR-5, PRP-8, THM-1, THM-2, CLR-23
compat: LiveCode
platforms: all
---

# bottomColor

The color of the shaded edge of a 3-D border. Empty means inherit from the owner, and finally from the light or dark theme. Applies to: every object except clips.

## Syntax

```syntax
the bottomColor of <object>
set the bottomColor of <object> to <value>
```

## Description

A color is a name (`navy`, `Light Steel Blue`, `gray50`), hexadecimal (`#F00`, `#FF0000`, `#FF000080`), whole numbers 0 to 255 (`255,0,0`, with alpha `255,0,0,128`), or ratios 0.0 to 1.0 when any part has a decimal point (`1.0,0,0,0.5`). It reads back as written. Setting it to empty makes it inherit again; `the effective` gives the color used.

## Examples

```xtalk
create button "B"
set the bottomColor of button "B" to "navy"
put the bottomColor of button "B"
set the bottomColor of button "B" to empty
put "[" & the bottomColor of button "B" & "]"
```

```output
navy
[]
```

## Related

[`effective`](effective.keyword.md), [`colorNames`](colorNames.function.md), [`colors`](colors.property.md)
