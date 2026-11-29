---
name: palette
type: command
layer: object model, backend
status: built
synonyms:
rules: WIN-2
compat: LiveCode
platforms: all
---

# palette

Opens a stack as a small utility window that stays above ordinary windows.

## Syntax

```syntax
palette stack <stack>
go stack <stack> as palette
```

## Description

`the mode of stack` reads it.

## Examples

```xtalk
create stack "Tool"
palette stack "Tool"
put the mode of stack "Tool"
```

```output
palette
```

## Related

[`mode`](mode.property.md), [`go`](go.command.md)
