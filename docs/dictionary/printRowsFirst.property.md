---
name: printRowsFirst
type: property
layer: engine, backend
status: built
synonyms:
rules: PRN-3
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# printRowsFirst

Whether printed cards go across the page first, and then down.

## Syntax

```syntax
set the printRowsFirst to {true | false}
the printRowsFirst
```

## Description

true at first. When false, they go down first, and then across. `reset printing` puts it back.

## Examples

```xtalk
set the printRowsFirst to "false"
put the printRowsFirst
```

```output
false
```

## Related

[`print`](print.command.md)
