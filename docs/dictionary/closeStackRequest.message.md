---
name: closeStackRequest
type: message
layer: object model, backend
status: built
synonyms:
rules: WIN-9
compat: LiveCode
platforms: all
---

# closeStackRequest

Sent when the person clicks a window's close button. A handler that doesn't pass it keeps the window open.

## Syntax

```syntax
on closeStackRequest
  <statements>
end closeStackRequest
```

## Description

Only the window manager (a backend) sends it; the `close stack` command closes directly.

## Examples

```xtalk
set the script of this stack to "on closeStackRequest; put asked; end closeStackRequest"
```

```output

```

## Related

[`closeStack`](closeStack.message.md)
