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
close socket <socket>
```

## Description

The close button in a window asks `closeStackRequest` first; this command closes directly.

`close socket s` closes a connection; a port number stops `accept` listening on it (SCK-1).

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
