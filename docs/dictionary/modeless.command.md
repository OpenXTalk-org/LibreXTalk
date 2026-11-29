---
name: modeless
type: command
layer: object model, backend
status: built
synonyms:
rules: WIN-2
compat: LiveCode
platforms: all
---

# modeless

Opens a stack as an ordinary window not meant for editing.

## Syntax

```syntax
modeless stack <stack>
go stack <stack> as modeless
```

## Description

`the mode of stack` reads it.

## Examples

```xtalk
create stack "Tool"
modeless stack "Tool"
put the mode of stack "Tool"
```

```output
modeless
```

## Related

[`mode`](mode.property.md), [`go`](go.command.md)
