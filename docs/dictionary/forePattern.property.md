---
name: forePattern
type: property
layer: object model, backend
status: built
synonyms: foregroundPattern, textPattern, thumbPattern
rules: PAT-1, PAT-2, PAT-3, PAT-7
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# forePattern

An image drawn over and over in place of an object's foreColor. Applies to: every object with colors.

## Syntax

```syntax
the forePattern of <object>
set the forePattern of <object> to <imageID>
set the forePattern of <object> to empty
the effective forePattern of <object>
```

## Description

The id of an image, as for [`backPattern`](backPattern.property.md). It is drawn for a graphic's lines, and fills the text of a field or button (PAT-7), as OpenXTalk does on Unix; on macOS and Windows OpenXTalk draws text in the color only. Text with its own foreColor, such as a chunk's, keeps it; checkbox and radio labels, tabs, and menu buttons keep their color. A [`foreGradient`](foreGradient.property.md) wins over it.

## Examples

```xtalk
create graphic "G"
set the foreColor of graphic "G" to "red"
set the forePattern of graphic "G" to 1001
put the forePattern of graphic "G" && "[" & the foreColor of graphic "G" & "]"
```

```output
1001 []
```

```xtalk
create field "Title"
set the textSize of field "Title" to 36
put "Striped" into field "Title"
set the forePattern of field "Title" to 12
put the forePattern of field "Title"
```

```output
12
```

## Related

[`patterns`](patterns.property.md), [`foreColor`](foreColor.property.md), [`foreGradient`](foreGradient.property.md)
