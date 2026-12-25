---
name: select
type: command
layer: core syntax, engine, backend
status: built
synonyms:
rules: SEL-1, SEL-2, SEL-8, SEL-15, CHK-12
compat: HyperCard, LiveCode
platforms: all
---

# select

Selects text in a field, puts the insertion point before or after it, or selects objects.

## Syntax

```syntax
select <chunk> of <field>
select <chunk> to <n> of <field>
select text of <field>
select before | after <chunk or text> of <field>
select before | after <field>
select <object> [and <object> ...]
select empty
```

## Description

The chunk is `char`, `word`, `item`, or `line`, and may be within another: `select word 2 of line 3 of field 1`. A web page shows the selection in the field. `select empty` clears it.

One card can be selected too, on its own, as in OpenXTalk: `select this card` makes it the selectedObject and deselects the rest; a card with controls is an error (SEL-15). A selected card gets no outline, and the arrow keys and dragging don't move it. Selected controls get a moving dashed outline in a web page. Selecting objects clears the selected text, and selecting text clears the selected objects.

## Examples

```xtalk
create field "F"
put "one two three" into field "F"
select word 2 of field "F"
put the selectedText
select after word 1 of field "F"
put the selectedChunk
```

```output
two
char 4 to 3 of field 1
```

## Related

[`selectedObject`](selectedObject.function.md), [`selectedText`](selectedText.function.md), [`find`](find.command.md)
