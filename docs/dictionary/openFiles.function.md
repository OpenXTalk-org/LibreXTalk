---
name: openFiles
type: function
layer: engine
status: built
synonyms:
rules: STR-1
compat: LiveCode
platforms: all
---

# openFiles

The files opened with `open file` and not yet closed, one per line, as their names were written.

## Syntax

```syntax
the openFiles
```

## Examples

```xtalk
put "[" & the openFiles & "]"
```

```output
[]
```

## Related

[`open`](open.command.md), [`close`](close.command.md), [`openProcesses`](openProcesses.function.md)
