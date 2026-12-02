---
name: scrollbar
type: object
layer: object model
status: built
synonyms: scrollbars, sb, sbs
rules:
compat: HyperCard, LiveCode
platforms: all
---

# scrollbar

A scrollbar or slider.

## Syntax

```syntax
scrollbar <number or name>
scrollbar id <id> [of stack <stack>]
<ordinal> scrollbar
scrollbar <n> of <object>
```

## Examples

```xtalk
create scrollbar "S"
put the endValue of scrollbar "S"
```

```output
100
```

## Related

[`create`](create.command.md), [`delete`](delete.command.md)
