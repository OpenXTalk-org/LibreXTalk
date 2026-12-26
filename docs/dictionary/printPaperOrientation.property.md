---
name: printPaperOrientation
type: property
layer: engine, backend
status: built
synonyms:
rules: PRN-3
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# printPaperOrientation

Whether pages are printed upright or on their side.

## Syntax

```syntax
set the printPaperOrientation to {"portrait" | "landscape" | "reverse portrait" | "reverse landscape"}
the printPaperOrientation
```

## Description

portrait at first. The reverse ones print like the others for now. `reset printing` puts it back.

## Examples

```xtalk
set the printPaperOrientation to "landscape"
put the printPaperOrientation
```

```output
landscape
```

## Related

[`print`](print.command.md)
