---
name: part
type: object
layer: object model
status: built
synonyms: control, widget, parts, controls, widgets
rules: OBJ-13
compat: HyperCard, LiveCode
platforms: all
---

# part

Any control: a group, button, field, scrollbar, image, graphic, or plain part.

## Syntax

```syntax
part <number or name>
part id <id> [of stack <stack>]
<ordinal> part
part <n> of <object>
```

## Description

`control` and `widget` mean the same, as in OpenXTalk. The object found keeps its own kind.

## Examples

```xtalk
create button "A"
create field "B"
put the number of controls
put the short name of part 2
```

```output
2
B
```

## Related

[`create`](create.command.md), [`delete`](delete.command.md)
