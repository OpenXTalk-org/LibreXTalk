---
name: focus
type: command
layer: core syntax, engine
status: built
synonyms:
rules: SEL-5
compat: LiveCode
platforms: all
---

# focus

Gives a field the insertion point, or takes it away.

## Syntax

```syntax
focus [on] <object>
focus on nothing
```

## Description

`focus on field "x"` puts the insertion point after the field's text, as `select after field "x"` does (SEL-5). Keyboard focus on other objects is not kept yet, so focusing a button changes nothing. `focus on nothing` clears the selection.

The word is a command only when `on`, `nothing`, or an object follows, so a handler named `focus` still works.

## Examples

```xtalk
create field "Name"
put "Ada" into field "Name"
focus on field "Name"
put the selectedChunk
```

```output
char 4 to 3 of field 1
```

## Related

[`select`](select.command.md), [`selectedText`](selectedText.function.md)
