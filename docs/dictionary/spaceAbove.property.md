---
name: spaceAbove
type: property
layer: object model, backend
status: built
synonyms:
rules: PAR-1 to PAR-6
compat: LiveCode, OpenXTalk
platforms: all
---

# spaceAbove

The space above a line of a field's text, in pixels. Applies to: lines of field text.

## Syntax

```syntax
the {effective |} spaceAbove of <chunk> of <field>
set the spaceAbove of <chunk> of <field> to {<pixels> | empty}
```

## Description

Only lines have it, not the field as a whole, as in OpenXTalk; `line 1 to -1` is every line. It is empty until set, and empty takes it away again; `the effective spaceAbove` is then 0. Any chunk stands for the lines it is in; lines that differ read as `mixed`. It adds to the [`spaceBelow`](spaceBelow.property.md) of the line before, and is never less than 0. How a line keeps it as text changes, and where it is saved: see [`firstIndent`](firstIndent.property.md).

## Examples

```xtalk
create field "F"
put "one" & return & "two" & return & "three" into field "F"
set the spaceAbove of line 2 to 3 of field "F" to 10
put the spaceAbove of line 2 of field "F" && the spaceAbove of line 1 to 2 of field "F"
put the effective spaceAbove of line 1 of field "F"
```

```output
10 mixed
0
```

## Related

[`spaceBelow`](spaceBelow.property.md), [`firstIndent`](firstIndent.property.md), [`leftIndent`](leftIndent.property.md), [`textHeight`](textHeight.property.md)
