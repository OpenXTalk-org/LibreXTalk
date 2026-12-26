---
name: listDepth
type: property
layer: object model, backend
status: built
synonyms:
rules: PAR-7 to PAR-11
compat: LiveCode, OpenXTalk
platforms: all
---

# listDepth

How deep in lists inside lists a line of a field is, from 1 to 16. Applies to: lines of field text.

## Syntax

```syntax
the {effective |} listDepth of <chunk> of <field>
set the listDepth of <chunk> of <field> to {<depth> | empty}
```

## Description

It is empty for a line that isn't in a list. A line given a [`listStyle`](listStyle.property.md) has depth 1 at first; a line given a listDepth without a style becomes a `disc` one. Each depth stands one [`listIndent`](listIndent.property.md) further in. Any chunk stands for the lines it is in; lines that differ read as `mixed`.

## Examples

```xtalk
create field "F"
put "one" & return & "two" into field "F"
set the listDepth of line 2 of field "F" to 2
put the listDepth of line 2 of field "F" && the listStyle of line 2 of field "F"
```

```output
2 disc
```

## Related

[`listStyle`](listStyle.property.md), [`listIndent`](listIndent.property.md), [`listIndex`](listIndex.property.md)
