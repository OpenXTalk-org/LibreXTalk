---
name: select
type: command
layer: core syntax, engine, backend
status: built
synonyms:
rules: SEL-1, SEL-2, CHK-12
compat: HyperCard, LiveCode
platforms: all
---

# select

Selects text in a field, or puts the insertion point before or after it.

## Syntax

```syntax
select <chunk> of <field>
select <chunk> to <n> of <field>
select text of <field>
select before | after <chunk or text> of <field>
select before | after <field>
select empty
```

## Description

The chunk is `char`, `word`, `item`, or `line`. A web page shows the selection in the field. `select empty` clears it.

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

[`selectedText`](selectedText.function.md), [`find`](find.command.md)
