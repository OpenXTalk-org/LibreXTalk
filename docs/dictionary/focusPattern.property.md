---
name: focusPattern
type: property
layer: object model
status: partial
synonyms: 
rules: PAT-1, PAT-2, PAT-6
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# focusPattern

An image for an object's focusColor. Applies to: every object with colors.

## Syntax

```syntax
the focusPattern of <object>
set the focusPattern of <object> to <imageID>
set the focusPattern of <object> to empty
the effective focusPattern of <object>
```

## Description

The id of an image, as for [`backPattern`](backPattern.property.md). It is drawn as a ring 2 pixels wide round a button or field while it has the focus, in place of the browser's own ring, unless its `showFocusBorder` or `traversalOn` is false (PAT-6). Not drawn yet on scrollbars.

## Examples

```xtalk
create graphic "G"
set the focusColor of graphic "G" to "red"
set the focusPattern of graphic "G" to 1001
put the focusPattern of graphic "G" && "[" & the focusColor of graphic "G" & "]"
```

```output
1001 []
```

## Related

[`patterns`](patterns.property.md), [`focusColor`](focusColor.property.md), [`focusGradient`](focusGradient.property.md)
