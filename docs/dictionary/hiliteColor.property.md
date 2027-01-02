---
name: hiliteColor
type: property
layer: object model
status: built
synonyms: highlightColor, highliteColor, hiliteColour, highlightColour, highliteColour, thirdColor, markerColor
rules: CLR-1 to CLR-5, PRP-8, THM-1, THM-2, CLR-23, SYN-9, SCB-7
compat: LiveCode
platforms: all
---

# hiliteColor

The color of selection, the hilited state, and a slider's fill (see [`filled`](filled.property.md)). Empty means inherit from the owner, and finally from the light or dark theme. Applies to: every object except clips.

## Syntax

```syntax
the hiliteColor of <object>
set the hiliteColor of <object> to <value>
```

## Description

A color is a name (`navy`, `Light Steel Blue`, `gray50`), hexadecimal (`#F00`, `#FF0000`, `#FF000080`), whole numbers 0 to 255 (`255,0,0`, with alpha `255,0,0,128`), or ratios 0.0 to 1.0 when any part has a decimal point (`1.0,0,0,0.5`). It reads back as written. Setting it to empty makes it inherit again; `the effective` gives the color used.

## Examples

```xtalk
create button "B"
set the hiliteColor of button "B" to "navy"
put the hiliteColor of button "B"
set the hiliteColor of button "B" to empty
put "[" & the hiliteColor of button "B" & "]"
```

```output
navy
[]
```

## Related

[`effective`](effective.keyword.md), [`colorNames`](colorNames.function.md), [`colors`](colors.property.md)
