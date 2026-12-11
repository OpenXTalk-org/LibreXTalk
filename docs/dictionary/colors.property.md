---
name: colors
type: property
layer: object model
status: partial
rules: CLR-6, CLR-1 to CLR-5, THM-1
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# colors

All eight colors of an object at once, one a line. Applies to: every object except clips.

## Syntax

```syntax
the colors of <object>
set the colors of <object> to <value>
the effective colors of <object>
```

## Description

The lines are, in order: [`foreColor`](foreColor.property.md), [`backColor`](backColor.property.md), [`hiliteColor`](hiliteColor.property.md), [`borderColor`](borderColor.property.md), [`topColor`](topColor.property.md), [`bottomColor`](bottomColor.property.md), [`shadowColor`](shadowColor.property.md), and [`focusColor`](focusColor.property.md). A line is empty when the object doesn't set that color and inherits it from its owner; [`the effective`](effective.keyword.md) colors gives the eight colors used.

Setting the colors sets each color whose line isn't empty and leaves the others as they are, so `set the colors of button 2 to the colors of button 1` copies them. A line that isn't a color, or more than eight lines, is an error and changes nothing.

In OpenXTalk the colors of an image are the colors its picture uses; libreXTalk doesn't give those yet.

## Examples

```xtalk
create button "B"
set the colors of button "B" to "navy" & return & "white"
put line 1 of the colors of button "B"
put the backColor of button "B"
put "[" & line 3 of the colors of button "B" & "]"
```

```output
navy
white
[]
```

## Related

[`colorNames`](colorNames.function.md), [`effective`](effective.keyword.md), [`properties`](properties.property.md)
