---
name: close
type: command
layer: object model
status: built
synonyms:
rules: WIN-3
compat: LiveCode
platforms: all
---

# close

Closes a stack's window. The stack stays in memory and gets `closeStack`.

## Syntax

```syntax
close stack <stack>
```

## Description

The close button in a window asks `closeStackRequest` first; this command closes directly.

## Examples

```xtalk
create stack "Other"
close stack "Other"
put the openStacks
```

```output
Untitled
```

## Related

[`closeStack`](closeStack.message.md), [`closeStackRequest`](closeStackRequest.message.md)
