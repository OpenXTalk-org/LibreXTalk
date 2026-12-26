---
name: minimizeBox
type: property
layer: object model
status: built
synonyms: collapseBox
rules: WIN-49
compat: LiveCode, OpenXTalk
platforms: all
---

# minimizeBox

Whether a stack's window has its minimize button. Applies to: stacks.

## Syntax

```syntax
the minimizeBox of <stack>
set the minimizeBox of <stack> to <true or false>
```

## Description

It is `minimize` in the stack's `decorations`, seen as a setting of its own: setting one changes the other. True for a new stack.

## Examples

```xtalk
set the decorations of this stack to "title,close"
put the minimizeBox of this stack
```

```output
false
```

## Related

[`decorations`](decorations.property.md), [`closeBox`](closeBox.property.md), [`maximizeBox`](maximizeBox.property.md)
