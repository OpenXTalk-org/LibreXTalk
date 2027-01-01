---
name: backColor
type: property
layer: object model
status: built
synonyms: backgroundColor, backColour, backgroundColour, secondColor, fillFore
rules: CLR-1 to CLR-5, PRP-8, THM-1, THM-2, CLR-23, SYN-9
compat: LiveCode
platforms: all
---

# backColor

The color of fill and surface. Empty means inherit from the owner, and finally from the light or dark theme. Applies to: every object except clips.

## Syntax

```syntax
the backColor of <object>
set the backColor of <object> to <value>
```

## Description

A color is a name (`navy`, `Light Steel Blue`, `gray50`), hexadecimal (`#F00`, `#FF0000`, `#FF000080`), whole numbers 0 to 255 (`255,0,0`, with alpha `255,0,0,128`), or ratios 0.0 to 1.0 when any part has a decimal point (`1.0,0,0,0.5`). It reads back as written. Setting it to empty makes it inherit again; `the effective` gives the color used.

A line of a field has a background color of its own, as wide as the line and behind that of its characters (PAR-13): `set the backColor of line 2 of field "F" to "yellow"` colors the line, and `of char 1 to -1 of line 2` only its text, as in OpenXTalk.

## Examples

```xtalk
create button "B"
set the backColor of button "B" to "navy"
put the backColor of button "B"
set the backColor of button "B" to empty
put "[" & the backColor of button "B" & "]"
```

```output
navy
[]
```

## Related

[`effective`](effective.keyword.md), [`colorNames`](colorNames.function.md), [`colors`](colors.property.md)
