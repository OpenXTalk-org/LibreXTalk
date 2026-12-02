---
name: openProcesses
type: function
layer: engine, host
status: built
synonyms:
rules: STR-3
compat: LiveCode
platforms: all
---

# openProcesses

The processes opened with `open process` and not yet closed, one per line, sorted. Empty where there are none, as in a web page.

## Syntax

```syntax
the openProcesses
```

## Examples

```xtalk
put "[" & the openProcesses & "]"
```

```output
[]
```

## Related

[`open`](open.command.md), [`kill`](kill.command.md), [`openFiles`](openFiles.function.md)
