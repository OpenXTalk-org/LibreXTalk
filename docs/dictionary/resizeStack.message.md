---
name: resizeStack
type: message
layer: object model, backend
status: built
synonyms:
rules: WIN-10, WIN-21
compat: LiveCode
platforms: all
---

# resizeStack

Sent after a stack's window is resized, with the new and old width and height. While the person drags a window's edge it is sent again and again, as the window changes, each time the handler before has finished, so the card can be laid out during the drag.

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
