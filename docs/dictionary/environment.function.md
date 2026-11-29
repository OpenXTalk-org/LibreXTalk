---
name: environment
type: function
layer: engine, host
status: built
synonyms:
rules: PLT-3
compat: LiveCode
platforms: all
---

# environment

What kind of program the engine runs in: `command line` (xt), `browser` (a web page), and later `development` and `standalone application`.

## Syntax

```syntax
the environment
```

## Description

Comes from the host.

## Examples

```xtalk
put the environment
```

```output
command line
```
