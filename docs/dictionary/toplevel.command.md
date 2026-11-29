---
name: toplevel
type: command
layer: object model, backend
status: built
synonyms:
rules: WIN-2
compat: LiveCode
platforms: all
---

# toplevel

Opens a stack as an ordinary window.

## Syntax

```syntax
toplevel stack <stack>
go stack <stack> as toplevel
```

## Description

`the mode of stack` reads it.

## Examples

```xtalk
create stack "Tool"
toplevel stack "Tool"
put the mode of stack "Tool"
```

```output
toplevel
```

## Related

[`mode`](mode.property.md), [`go`](go.command.md)
