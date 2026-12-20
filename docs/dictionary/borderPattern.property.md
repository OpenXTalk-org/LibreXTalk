---
name: borderPattern
type: property
layer: object model
status: partial
synonyms: 
rules: PAT-1, PAT-2
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# borderPattern

An image for an object's borderColor. Applies to: every object with colors.

## Syntax

```syntax
the borderPattern of <object>
set the borderPattern of <object> to <imageID>
set the borderPattern of <object> to empty
the effective borderPattern of <object>
```

## Description

The id of an image, as for [`backPattern`](backPattern.property.md). It is kept, and saved in stack files, but not drawn yet.

## Examples

```xtalk
create graphic "G"
set the borderColor of graphic "G" to "red"
set the borderPattern of graphic "G" to 1001
put the borderPattern of graphic "G" && "[" & the borderColor of graphic "G" & "]"
```

```output
1001 []
```

## Related

[`patterns`](patterns.property.md), [`borderColor`](borderColor.property.md), [`borderGradient`](borderGradient.property.md)
