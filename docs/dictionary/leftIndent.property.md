---
name: leftIndent
type: property
layer: object model, backend
status: built
synonyms:
rules: PAR-1 to PAR-6
compat: LiveCode, OpenXTalk
platforms: all
---

# leftIndent

How far in from the left a line of a field's text is, in pixels, in every row it wraps to. Applies to: lines of field text.

## Syntax

```syntax
the {effective |} leftIndent of <chunk> of <field>
set the leftIndent of <chunk> of <field> to {<pixels> | empty}
```

## Description

Only lines have it, not the field as a whole, as in OpenXTalk; `line 1 to -1` is every line. It is empty until set, and empty takes it away again; `the effective leftIndent` is then 0. Any chunk stands for the lines it is in; lines that differ read as `mixed`. A negative number moves the line out. How a line keeps it as text changes, and where it is saved: see [`firstIndent`](firstIndent.property.md).

## Examples

```xtalk
create field "F"
put "one" & return & "two" & return & "three" into field "F"
set the leftIndent of line 2 to 3 of field "F" to 10
put the leftIndent of line 2 of field "F" && the leftIndent of line 1 to 2 of field "F"
put the effective leftIndent of line 1 of field "F"
```

```output
10 mixed
0
```

## Related

[`firstIndent`](firstIndent.property.md), [`rightIndent`](rightIndent.property.md), [`spaceAbove`](spaceAbove.property.md), [`spaceBelow`](spaceBelow.property.md)
