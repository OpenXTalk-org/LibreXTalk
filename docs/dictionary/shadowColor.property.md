---
name: shadowColor
type: property
layer: object model
status: built
synonyms: shadowColour, seventhColor
rules: CLR-1 to CLR-5, PRP-8, THM-1, THM-2, CLR-23
compat: LiveCode
platforms: all
---

# shadowColor

The color of the drop shadow. Empty means inherit from the owner, and finally from the light or dark theme. Applies to: every object except clips.

## Syntax

```syntax
the shadowColor of <object>
set the shadowColor of <object> to <value>
```

## Description

A color is a name (`navy`, `Light Steel Blue`, `gray50`), hexadecimal (`#F00`, `#FF0000`, `#FF000080`), whole numbers 0 to 255 (`255,0,0`, with alpha `255,0,0,128`), or ratios 0.0 to 1.0 when any part has a decimal point (`1.0,0,0,0.5`). It reads back as written. Setting it to empty makes it inherit again; `the effective` gives the color used.

## Examples

```xtalk
create button "B"
set the shadowColor of button "B" to "navy"
put the shadowColor of button "B"
set the shadowColor of button "B" to empty
put "[" & the shadowColor of button "B" & "]"
```

```output
navy
[]
```

## Related

[`effective`](effective.keyword.md), [`colorNames`](colorNames.function.md), [`colors`](colors.property.md)
