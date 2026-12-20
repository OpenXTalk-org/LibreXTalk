---
name: topPattern
type: property
layer: object model
status: partial
synonyms: 
rules: PAT-1, PAT-2, PAT-6
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# topPattern

An image for an object's topColor. Applies to: every object with colors.

## Syntax

```syntax
the topPattern of <object>
set the topPattern of <object> to <imageID>
set the topPattern of <object> to empty
the effective topPattern of <object>
```

## Description

The id of an image, as for [`backPattern`](backPattern.property.md). It is drawn in place of the [`topColor`](topColor.property.md) on the edges of a button, field, group, or graphic whose `showBorder` and [`threeD`](threeD.property.md) are true (PAT-6): above and at the left of a button or graphic, which stand out, and below and at the right of a field or group, which are pushed in, as is a pressed button. Not drawn yet on images, players, and scrollbars.

## Examples

```xtalk
create graphic "G"
set the topColor of graphic "G" to "red"
set the topPattern of graphic "G" to 1001
put the topPattern of graphic "G" && "[" & the topColor of graphic "G" & "]"
```

```output
1001 []
```

## Related

[`patterns`](patterns.property.md), [`topColor`](topColor.property.md), [`topGradient`](topGradient.property.md)
