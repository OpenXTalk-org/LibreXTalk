---
name: printMargins
type: property
layer: engine, backend
status: built
synonyms:
rules: PRN-3
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# printMargins

The blank space at each edge of a printed page, in points (72 to an inch).

## Syntax

```syntax
set the printMargins to <left>,<top>,<right>,<bottom>
the printMargins
```

## Description

72,72,72,72 at first: an inch on each side. Set it before `open printing`. `reset printing` puts it back.

## Examples

```xtalk
set the printMargins to "36,36,36,36"
put the printMargins
```

```output
36,36,36,36
```

## Related

[`print`](print.command.md)
