---
name: colors
type: property
layer: object model
status: partial
rules: CLR-6, CLR-1 to CLR-5, THM-1, IMG-14
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# colors

All eight colors of an object at once, one a line; for an image, the table of colors in its picture. Applies to: every object except clips.

## Syntax

```syntax
the colors of <object>
set the colors of <object> to <value>
the effective colors of <object>
```

## Description

The lines are, in order: [`foreColor`](foreColor.property.md), [`backColor`](backColor.property.md), [`hiliteColor`](hiliteColor.property.md), [`borderColor`](borderColor.property.md), [`topColor`](topColor.property.md), [`bottomColor`](bottomColor.property.md), [`shadowColor`](shadowColor.property.md), and [`focusColor`](focusColor.property.md). A line is empty when the object doesn't set that color and inherits it from its owner; [`the effective`](effective.keyword.md) colors gives the eight colors used.

Setting the colors sets each color whose line isn't empty and leaves the others as they are, so `set the colors of button 2 to the colors of button 1` copies them. A line that isn't a color, or more than eight lines, is an error and changes nothing.

**The colors of an image** are its picture's own, as in OpenXTalk: as many lines as its table of colors has, up to 256. Setting them recolors the picture: the first line takes the place of the first color wherever the picture has it, and so on. An empty line leaves its color as it is, and lines past the end of the table aren't used. Only the table changes, so nothing is lost, and a GIF that moves keeps its frames.

GIF pictures have such a table, and so do PNG pictures with 256 colors or fewer, such as painted ones. A photo has none: its colors are empty, and setting them is an error. To give it a table, [`export`](export.command.md) it `as PNG with optimized palette`. To match a picture to the nearest colors of a list instead of replacing them, export it `with palette`.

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

```xtalk norun
-- Swap the first two colors of a GIF.
put the colors of image "Logo" into tColors
put line 2 of tColors & return & line 1 of tColors into line 1 to 2 of tColors
set the colors of image "Logo" to tColors
```

## Related

[`colorNames`](colorNames.function.md), [`effective`](effective.keyword.md), [`properties`](properties.property.md)
