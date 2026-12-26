---
name: maximizeBox
type: property
layer: object model
status: built
synonyms: zoomBox
rules: WIN-49
compat: LiveCode, OpenXTalk
platforms: all
---

# maximizeBox

Whether a stack's window has its maximize button. Applies to: stacks.

## Syntax

```syntax
the maximizeBox of <stack>
set the maximizeBox of <stack> to <true or false>
```

## Description

It is `maximize` in the stack's `decorations`, seen as a setting of its own: setting one changes the other. True for a new stack.

## Examples

```xtalk
set the decorations of this stack to "title"
set the maximizeBox of this stack to true
put the decorations of this stack
```

```output
title,maximize
```

## Related

[`decorations`](decorations.property.md), [`closeBox`](closeBox.property.md), [`minimizeBox`](minimizeBox.property.md)
