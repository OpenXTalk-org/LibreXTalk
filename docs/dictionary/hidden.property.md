---
name: hidden
type: property
layer: object model, backend
status: built
synonyms:
rules: PAR-12 to PAR-15
compat: LiveCode, OpenXTalk
platforms: all
---

# hidden

Is a line of a field hidden? Applies to: lines of field text.

## Syntax

```syntax
the hidden of <chunk> of <field>
set the hidden of <chunk> of <field> to {true | false}
```

## Description

A hidden line is not drawn and takes no room, but it is still part of the text: it is counted, read, and saved as any other. It is false until set. Any chunk stands for the lines it is in, and lines that differ read as `mixed`. To hide a whole object, use [`visible`](visible.property.md).

## Examples

```xtalk
create field "F"
put "Question" & return & "the answer" into field "F"
set the hidden of line 2 of field "F" to true
put the hidden of line 2 of field "F" && line 2 of field "F"
```

```output
true the answer
```

## Related

[`visible`](visible.property.md), [`htmlText`](htmlText.property.md), [`spaceAbove`](spaceAbove.property.md)
