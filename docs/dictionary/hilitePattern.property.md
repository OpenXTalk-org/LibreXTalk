---
name: hilitePattern
type: property
layer: object model, backend
status: built
synonyms: markerPattern, thirdPattern
rules: PAT-1, PAT-2, PAT-3
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# hilitePattern

An image drawn over and over in place of an object's hiliteColor. Applies to: every object with colors.

## Syntax

```syntax
the hilitePattern of <object>
set the hilitePattern of <object> to <imageID>
set the hilitePattern of <object> to empty
the effective hilitePattern of <object>
```

## Description

The id of an image, as for [`backPattern`](backPattern.property.md). It is drawn on a button while it is highlighted. For chosen text and a graphic's markers it is kept, but not drawn yet.

## Examples

```xtalk
create graphic "G"
set the hiliteColor of graphic "G" to "red"
set the hilitePattern of graphic "G" to 1001
put the hilitePattern of graphic "G" && "[" & the hiliteColor of graphic "G" & "]"
```

```output
1001 []
```

## Related

[`patterns`](patterns.property.md), [`hiliteColor`](hiliteColor.property.md), [`hiliteGradient`](hiliteGradient.property.md)
