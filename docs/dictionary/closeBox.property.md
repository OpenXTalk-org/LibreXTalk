---
name: closeBox
type: property
layer: object model
status: built
synonyms:
rules: WIN-49
compat: LiveCode, OpenXTalk
platforms: all
---

# closeBox

Whether a stack's window has its close button. Applies to: stacks.

## Syntax

```syntax
the closeBox of <stack>
set the closeBox of <stack> to <true or false>
```

## Description

It is `close` in the stack's `decorations`, seen as a setting of its own: setting one changes the other. True for a new stack.

## Examples

```xtalk
set the closeBox of this stack to false
put the decorations of this stack
```

```output
title,menu,minimize,maximize
```

## Related

[`decorations`](decorations.property.md), [`minimizeBox`](minimizeBox.property.md), [`maximizeBox`](maximizeBox.property.md)
