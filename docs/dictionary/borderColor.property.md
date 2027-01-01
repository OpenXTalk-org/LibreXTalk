---
name: borderColor
type: property
layer: object model
status: built
synonyms: borderColour, fourthColor, penBack, markerFillColor
rules: CLR-1 to CLR-5, PRP-8, THM-1, THM-2, CLR-23, SYN-9
compat: LiveCode
platforms: all
---

# borderColor

The color of the border. Empty means inherit from the owner, and finally from the light or dark theme. Applies to: every object except clips.

## Syntax

```syntax
the borderColor of <object>
set the borderColor of <object> to <value>
```

## Description

A color is a name (`navy`, `Light Steel Blue`, `gray50`), hexadecimal (`#F00`, `#FF0000`, `#FF000080`), whole numbers 0 to 255 (`255,0,0`, with alpha `255,0,0,128`), or ratios 0.0 to 1.0 when any part has a decimal point (`1.0,0,0,0.5`). It reads back as written. Setting it to empty makes it inherit again; `the effective` gives the color used.

A line of a field with a [`borderWidth`](borderWidth.property.md) of its own may have its own borderColor (PAR-12): `set the borderColor of line 2 of field "F" to "red"`. Without one, its border is the color of the text.

## Examples

```xtalk
create button "B"
set the borderColor of button "B" to "navy"
put the borderColor of button "B"
set the borderColor of button "B" to empty
put "[" & the borderColor of button "B" & "]"
```

```output
navy
[]
```

## Related

[`effective`](effective.keyword.md), [`colorNames`](colorNames.function.md), [`colors`](colors.property.md)
