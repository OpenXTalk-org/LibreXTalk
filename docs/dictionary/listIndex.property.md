---
name: listIndex
type: property
layer: object model, backend
status: built
synonyms:
rules: PAR-7 to PAR-11
compat: LiveCode, OpenXTalk
platforms: all
---

# listIndex

The number a line of a field has in its list, for a list that doesn't start from 1. Applies to: lines of field text.

## Syntax

```syntax
the {effective |} listIndex of <chunk> of <field>
set the listIndex of <chunk> of <field> to {<number> | empty}
```

## Description

It is empty until set: a line is then numbered one more than the one before it at its [`listDepth`](listDepth.property.md). The lines after it count on from it. A number below 1 becomes 1. It shows only with a [`listStyle`](listStyle.property.md) that numbers. A line put after it doesn't take it, as it does the other settings.

OpenXTalk has this property, but its Dictionary doesn't.

## Examples

```xtalk
create field "F"
put "five" & return & "six" into field "F"
set the listStyle of line 1 to 2 of field "F" to "decimal"
set the listIndex of line 1 of field "F" to 5
put the listIndex of line 1 of field "F" & "," & the listIndex of line 2 of field "F"
```

```output
5,
```

## Related

[`listStyle`](listStyle.property.md), [`listDepth`](listDepth.property.md)
