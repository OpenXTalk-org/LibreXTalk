---
name: firstIndent
type: property
layer: object model, backend
status: built
synonyms:
rules: PAR-1 to PAR-6
compat: LiveCode, OpenXTalk
platforms: all
---

# firstIndent

How far in the first row of a line of a field's text starts, in pixels; a negative number starts it further out than the rows it wraps to. Applies to: fields, and lines of their text.

## Syntax

```syntax
the firstIndent of <field>
set the firstIndent of <field> to <pixels>
the {effective |} firstIndent of <chunk> of <field>
set the firstIndent of <chunk> of <field> to {<pixels> | empty}
```

## Description

A field's firstIndent, 0 at first, is for every line that has none of its own; a line's own is empty until it is set, and empty takes it away again. `the effective firstIndent` of a line is the one it is drawn with. It is added to the line's [`leftIndent`](leftIndent.property.md): with a leftIndent of 20 and a firstIndent of -20, only the wrapped rows are indented.

A line here is a line of the text, however many rows it wraps to. Any chunk stands for the lines it is in; lines that differ read as `mixed`. A value is a whole number of pixels, from -32767 to 32767.

A line keeps its settings as text changes around it: a line split in two gives them to both halves, lines joined take the first one's, and a new line takes those of the line before it. They are saved with the stack, and are in the field's `htmlText`, `styledText`, and `RTFText`, but not in its `markdownText`.

## Examples

```xtalk
create field "F"
put "one" & return & "two" into field "F"
set the firstIndent of field "F" to 12
set the firstIndent of line 2 of field "F" to -5
put the firstIndent of field "F" && the firstIndent of line 2 of field "F"
put the effective firstIndent of line 1 of field "F"
put the htmlText of line 2 of field "F"
```

```output
12 -5
12
<p firstindent="-5">two</p>
```

## Related

[`leftIndent`](leftIndent.property.md), [`rightIndent`](rightIndent.property.md), [`spaceAbove`](spaceAbove.property.md), [`spaceBelow`](spaceBelow.property.md), [`textAlign`](textAlign.property.md)
