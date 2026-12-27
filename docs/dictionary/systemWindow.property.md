---
name: systemWindow
type: property
layer: object model, backend
status: built
synonyms:
rules: WIN-54
compat: LiveCode, OpenXTalk
platforms: all
---

# systemWindow

Whether a stack's window stays in front of the others, and looks like a palette. Applies to: stacks (false at first).

## Syntax

```syntax
set the systemWindow of <stack> to true | false
get the systemWindow of <stack>
```

## Description

It is the same as having `system` among the stack's [`decorations`](decorations.property.md). In the Mac app it stays in front of other programs' windows too, while they are in use; in a web page, in front of the page's other stacks. Not yet: in front of other programs on Windows and Linux.

## Examples

```xtalk
set the decorations of this stack to "title,close"
set the systemWindow of this stack to true
put the decorations of this stack
```

```output
title,close,system
```

## Related

[`decorations`](decorations.property.md), [`palette`](palette.command.md)
