---
name: bottomPattern
type: property
layer: object model
status: partial
synonyms: 
rules: PAT-1, PAT-2
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# bottomPattern

An image for an object's bottomColor. Applies to: every object with colors.

## Syntax

```syntax
the bottomPattern of <object>
set the bottomPattern of <object> to <imageID>
set the bottomPattern of <object> to empty
the effective bottomPattern of <object>
```

## Description

The id of an image, as for [`backPattern`](backPattern.property.md). It is kept, and saved in stack files, but not drawn yet.

## Examples

```xtalk
create graphic "G"
set the bottomColor of graphic "G" to "red"
set the bottomPattern of graphic "G" to 1001
put the bottomPattern of graphic "G" && "[" & the bottomColor of graphic "G" & "]"
```

```output
1001 []
```

## Related

[`patterns`](patterns.property.md), [`bottomColor`](bottomColor.property.md), [`bottomGradient`](bottomGradient.property.md)
