---
name: printTitle
type: property
layer: engine, backend
status: built
synonyms:
rules: PRN-3
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# printTitle

The name of the print job.

## Syntax

```syntax
set the printTitle to <text>
the printTitle
```

## Description

Empty at first, which leaves it to the page. The system shows it in its list of jobs, and a browser suggests it as the name of a PDF. `reset printing` puts it back.

## Examples

```xtalk
set the printTitle to "My Cards"
put the printTitle
```

```output
My Cards
```

## Related

[`print`](print.command.md)
