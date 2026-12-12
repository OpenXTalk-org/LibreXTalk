---
name: traversalOn
type: property
layer: object model, backend
status: built
synonyms: 
rules: FOC-1
compat: LiveCode, OpenXTalk
platforms: all
---

# traversalOn

Whether the Tab key stops at a control. Applies to: buttons, fields, scrollbars, players, groups (true at first), images and graphics (false at first).

## Syntax

```syntax
set the traversalOn of <object> to <value>
get the traversalOn of <object>
```

## Description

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
