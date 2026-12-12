---
name: showLines
type: property
layer: object model, backend
status: built
synonyms: 
rules: FLP-2
compat: HyperCard, LiveCode, OpenXTalk
platforms: all
---

# showLines

Whether a field draws a line under each line of text, as on ruled paper. Applies to: fields (false at first).

## Syntax

```syntax
set the showLines of <object> to <value>
get the showLines of <object>
```

## Description

The lines are a line's height apart: the [`textHeight`](textHeight.property.md), and they move with the text as it scrolls. HyperCard 2 has the same property.

## Examples

```xtalk
create stack "Try showLines"
go stack "Try showLines"
create field "One"
set the showLines of field "One" to true
put the showLines of field "One"
```

```output
true
```

## Related

[`textHeight`](textHeight.property.md), [`hGrid`](hGrid.property.md)
