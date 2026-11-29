---
name: screenRect
type: function
layer: engine, host
status: built
synonyms:
rules: WIN-4
compat: LiveCode
platforms: all
---

# screenRect

The screen's rectangle, from the host: the browser window in a web page; empty in a terminal.

## Syntax

```syntax
the screenRect
```

## Examples

```xtalk
put "[" & the screenRect & "]"
```

```output
[]
```
