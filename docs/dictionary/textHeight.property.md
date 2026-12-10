---
name: textHeight
type: property
layer: object model, backend
status: built
synonyms: fixedLineHeight, rowHeight
rules: TBL-4, TBL-5
compat: HyperCard, LiveCode, OpenXTalk, MediaTalk
platforms: all
---

# textHeight

The height of each line of a field, in pixels, while its `fixedLineHeight` is true (as it is at first). Applies to: fields.

## Syntax

```syntax
set the textHeight of <field> to <pixels>
set the fixedLineHeight of <field> to {true | false}
```

## Description

Until a script sets it, the textHeight is 4/3 of the field's textSize, rounded down: 16 for 12-point text, as OpenXTalk gives it. Setting the textSize brings it back to that. It is 4 or more. With the fixedLineHeight false, each line is as tall as its text. `rowHeight` is MediaTalk's name for it.

## Examples

```xtalk
create field "Notes"
put the textHeight of field "Notes"
set the textSize of field "Notes" to 14
put the textHeight of field "Notes"
```

```output
16
18
```

## Related

[`textSize`](textSize.property.md)
