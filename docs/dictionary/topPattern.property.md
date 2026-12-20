---
name: topPattern
type: property
layer: object model
status: partial
synonyms: 
rules: PAT-1, PAT-2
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

The id of an image, as for [`backPattern`](backPattern.property.md). It is kept, and saved in stack files, but not drawn yet.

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
