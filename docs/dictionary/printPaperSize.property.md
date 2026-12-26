---
name: printPaperSize
type: property
layer: engine, backend
status: built
synonyms:
rules: PRN-3
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# printPaperSize

The size of the paper to print on, in points (72 to an inch).

## Syntax

```syntax
set the printPaperSize to <width>,<height>
the printPaperSize
```

## Description

612,792 at first, US Letter; A4 is 595,842. It is the paper as it stands upright: `the printPaperOrientation` turns it. The print dialog may offer the person other sizes. `reset printing` puts it back.

## Examples

```xtalk
set the printPaperSize to "595,842"
put the printPaperSize
```

```output
595,842
```

## Related

[`print`](print.command.md)
