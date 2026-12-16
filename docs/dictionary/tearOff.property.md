---
name: tearOff
type: property
layer: object model, backend
status: built
synonyms:
helpers: xtTearOffMenu
rules: MNU-29
compat: 
platforms: all
---

# tearOff

Whether a stack shown as a menu can be dragged off by the strip at its top, to stay open as a palette. Applies to: stacks.

## Syntax

```syntax
the tearOff of <stack>
set the tearOff of <stack> to <value>
```

## Description

False at first. It is only for a stack menu opened by a button or a script: the menus of a menubar can't be torn off, on any platform. What is chosen in the palette still goes to the button whose menu it was, so the button's `menuPick` handler needs no change. HyperCard's Tools menu worked this way.

## Examples

```xtalk
create stack "Brushes"
set the tearOff of stack "Brushes" to true
put the tearOff of stack "Brushes"
```

```output
true
```

## Related

[`menuName`](menuName.property.md), [`palette`](palette.command.md)
