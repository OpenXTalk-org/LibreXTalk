---
name: printCardBorders
type: property
layer: engine, backend
status: built
synonyms:
rules: PRN-3
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# printCardBorders

Whether each printed card has a line around it.

## Syntax

```syntax
set the printCardBorders to {true | false}
the printCardBorders
```

## Description

false at first. `reset printing` puts it back.

## Examples

```xtalk
set the printCardBorders to "true"
put the printCardBorders
```

```output
true
```

## Related

[`print`](print.command.md)
