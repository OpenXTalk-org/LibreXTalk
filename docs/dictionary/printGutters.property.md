---
name: printGutters
type: property
layer: engine, backend
status: built
synonyms:
rules: PRN-3
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# printGutters

The blank space between cards printed on one page, in points (72 to an inch).

## Syntax

```syntax
set the printGutters to <columnSpace>,<rowSpace>
the printGutters
```

## Description

36,36 at first: half an inch between columns, and between rows. `reset printing` puts it back.

## Examples

```xtalk
set the printGutters to "9,27"
put the printGutters
```

```output
9,27
```

## Related

[`print`](print.command.md)
