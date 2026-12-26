---
name: printScale
type: property
layer: engine, backend
status: built
synonyms:
rules: PRN-3
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# printScale

How many points on paper a pixel of a card takes.

## Syntax

```syntax
set the printScale to <number>
the printScale
```

## Description

1 at first: a card 360 wide is printed 5 inches across. 0.5 prints cards half as large. It must be above 0. `print ... into` a rect has its own size instead. `reset printing` puts it back.

## Examples

```xtalk
set the printScale to "0.5"
put the printScale
```

```output
0.5
```

## Related

[`print`](print.command.md)
