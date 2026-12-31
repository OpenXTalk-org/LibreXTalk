---
name: traversalOn
type: property
layer: object model, backend
status: built
synonyms: 
rules: FOC-1, KEY-15
compat: LiveCode, OpenXTalk
platforms: all
---

# traversalOn

Whether a control can have the keyboard focus. Applies to: buttons, fields, scrollbars, players, groups (true at first), images and graphics (false at first).

## Syntax

```syntax
set the traversalOn of <object> to <value>
get the traversalOn of <object>
```

## Description

The control with the focus gets the keys that are pressed: their messages (`arrowKey`, `keyDown`, and the rest) go to it, then up its message path to its card and stack. With no control focused, they go to the current card.

With it false, Tab passes the control by, and a click doesn't leave it with the keyboard focus for Tab to start from. The first values are those OpenXTalk gives a new control of each kind. A card never takes the focus.

## Examples

```xtalk
create stack "Try traversalOn"
go stack "Try traversalOn"
create button "One"
set the traversalOn of button "One" to false
put the traversalOn of button "One"
```

```output
false
```

## Related

[`showFocusBorder`](showFocusBorder.property.md)
