---
name: modal
type: command
layer: object model, backend
status: built
synonyms:
rules: WIN-2, WIN-11
compat: LiveCode
platforms: all
---

# modal

Opens a stack as a window in front of everything; where the host shows windows, the script that opens it waits until it closes.

## Syntax

```syntax
modal stack <stack>
go stack <stack> as modal
```

## Description

`the mode of stack` reads it.

## Examples

```xtalk
create stack "Tool"
modal stack "Tool"
put the mode of stack "Tool"
```

```output
modal
```

## Related

[`mode`](mode.property.md), [`go`](go.command.md)
