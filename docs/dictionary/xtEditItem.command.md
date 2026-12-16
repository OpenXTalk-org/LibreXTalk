---
name: xtEditItem
type: command
layer: standard library
status: built
synonyms:
rules: CPY-8
compat: HyperCard
platforms: all
---

# xtEditItem

Does what one of HyperCard's Edit-menu items did, for the standard `doMenu` handler.

## Syntax

```syntax
xtEditItem <verb>, <what>
```

## Description

The verb is Cut, Copy, Paste, or Clear; what it acts on is Text, Button, Field, or Card. Scripts use [`doMenu`](doMenu.command.md)` "Copy Text"` instead (CPY-8).

## Examples

```xtalk
create field "F"
put "one two" into field "F"
select word 2 of field "F"
xtEditItem "Copy", "Text"
put the clipboardData["text"]
```

```output
two
```

## Related

[`doMenu`](doMenu.command.md), [`copy`](copy.command.md)
