---
name: layer
type: property
layer: object model
status: built
synonyms:
rules: OBJ-36
compat: LiveCode
platforms: all
---

# layer

Where an object is among the others, from 1 at the back. Applies to: controls, cards.

## Syntax

```syntax
the layer of <object>
set the layer of <object> to <number>
set the layer of <object> to top
set the layer of <object> to bottom
```

## Description

A control's layer is its place among all the controls on its card, counting those in groups. A control moves around groups, never into one, and a control inside a group can't change its layer; [`relayer`](relayer.command.md) goes in and out of groups. A shared group moves on the current card only. A card's layer is its place in the stack.

## Examples

```xtalk
create button "A"
create button "B"
set the layer of button "A" to top
put the layer of button "A"
```

```output
2
```

## Related

[`relayer`](relayer.command.md), [`background`](background.object.md)
