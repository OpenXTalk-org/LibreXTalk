---
name: foreColor
type: property
layer: object model
status: built
synonyms: foregroundColor, textColor, foreColour, foregroundColour, textColour, firstColor, penFore
rules: CLR-1 to CLR-5, PRP-8, THM-1, THM-2, CLR-23, SYN-9
compat: LiveCode
platforms: all
---

# foreColor

The color of text and lines. Empty means inherit from the owner, and finally from the light or dark theme. Applies to: every object except clips.


A chunk of a field's text can have its own `foreColor` (also `textColor`) and `backColor` (STY-3): `set the textColor of line 2 of field 1 to "red"`.
## Syntax

```syntax
the foreColor of <object>
set the foreColor of <object> to <value>
```

## Description

A color is a name (`navy`, `Light Steel Blue`, `gray50`), hexadecimal (`#F00`, `#FF0000`, `#FF000080`), whole numbers 0 to 255 (`255,0,0`, with alpha `255,0,0,128`), or ratios 0.0 to 1.0 when any part has a decimal point (`1.0,0,0,0.5`). It reads back as written. Setting it to empty makes it inherit again; `the effective` gives the color used.

## Examples

```xtalk
create button "B"
set the foreColor of button "B" to "navy"
put the foreColor of button "B"
set the foreColor of button "B" to empty
put "[" & the foreColor of button "B" & "]"
```

```output
navy
[]
```

## Related

[`effective`](effective.keyword.md), [`colorNames`](colorNames.function.md), [`colors`](colors.property.md)
