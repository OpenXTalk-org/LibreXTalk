---
name: type
type: command
layer: core syntax, engine
status: built
synonyms:
rules: SEL-7
compat: HyperCard, LiveCode
platforms: all
---

# type

Types text into the selected field, as if the person had typed it: the selection is replaced and the insertion point ends up after the new text. With nothing selected, nothing happens.

## Syntax

```syntax
type <text> [with <modifier keys>]
```

## Description

The same as `put <text> into the selection`. Modifier keys after `with` (`commandKey`, `shiftKey`, `optionKey`) are read and set aside for now; they don't choose menu items yet. A script that defines its own `on type` handler calls that instead.

## Examples

```xtalk
create field "f"
put "ac" into fld "f"
select after char 1 of fld "f"
type "b"
put fld "f"
```

```output
abc
```

## Related

[`select`](select.command.md), [`put`](put.command.md)
