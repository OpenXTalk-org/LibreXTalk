---
name: shadowPattern
type: property
layer: object model
status: partial
synonyms: 
rules: PAT-1, PAT-2
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# shadowPattern

An image for an object's shadowColor. Applies to: every object with colors.

## Syntax

```syntax
the shadowPattern of <object>
set the shadowPattern of <object> to <imageID>
set the shadowPattern of <object> to empty
the effective shadowPattern of <object>
```

## Description

The id of an image, as for [`backPattern`](backPattern.property.md). It is kept, and saved in stack files, but not drawn yet.

## Examples

```xtalk
create graphic "G"
set the shadowColor of graphic "G" to "red"
set the shadowPattern of graphic "G" to 1001
put the shadowPattern of graphic "G" && "[" & the shadowColor of graphic "G" & "]"
```

```output
1001 []
```

## Related

[`patterns`](patterns.property.md), [`shadowColor`](shadowColor.property.md), [`shadowGradient`](shadowGradient.property.md)
