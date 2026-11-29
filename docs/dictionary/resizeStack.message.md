---
name: resizeStack
type: message
layer: object model, backend
status: built
synonyms:
rules: WIN-10
compat: LiveCode
platforms: all
---

# resizeStack

Sent after a stack's window is resized, with the new and old width and height.

## Syntax

```syntax
on resizeStack newWidth, newHeight, oldWidth, oldHeight
```

## Examples

```xtalk
set the script of this stack to "on resizeStack w, h; put w && h; end resizeStack"
```

```output

```
