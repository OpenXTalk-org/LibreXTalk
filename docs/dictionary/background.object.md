---
name: background
type: object
layer: object model
status: built
synonyms: bkgnd, bg, backgrounds, bkgnds, bgs
rules:
compat: HyperCard, LiveCode
platforms: all
---

# background

A background: the layout cards share. Parts on it appear on every card that uses it.

## Syntax

```syntax
background <number or name>
background id <id> [of stack <stack>]
<ordinal> background
background <n> of <object>
```

## Examples

```xtalk
put the number of backgrounds
```

```output
1
```

## Related

[`create`](create.command.md), [`place`](place.command.md), [`delete`](delete.command.md)
