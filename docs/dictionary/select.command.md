---
name: select
type: command
layer: core syntax, engine, backend
status: built
synonyms:
rules: SEL-1, SEL-2, SEL-8, SEL-15, SEL-22, SEL-23, SEL-25, CHK-12
compat: HyperCard, LiveCode
platforms: all
---

# select

Selects text in a field, puts the insertion point before or after it, or selects objects.

## Syntax

```syntax
select <chunk> of <field>
select <chunk> to <n> of <field>
select [the] text of <field>
select before | after <chunk or text> of <field>
select before | after <field>
select <object> [and <object> ...]
select line <n> of <menu button>
select empty
```

## Description

The chunk is `char`, `word`, `item`, or `line`, and may be within another: `select word 2 of line 3 of field 1`. A web page shows the selection in the field. `select empty` clears it, and so does an empty line number, as in `select line empty of field 1` (SEL-22); a list field lets go of its line.

`select line 2 of button "Menu"`, or `select last line of` it, makes a menu button show that line, as in HyperCard 2; 0 or empty shows none. No `menuPick` is sent, as nobody picked it (SEL-23).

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
