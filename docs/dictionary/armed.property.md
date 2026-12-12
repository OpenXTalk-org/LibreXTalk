---
name: armed
type: property
layer: object model, backend
status: built
synonyms: autoArm, armBorder, armFill
rules: BTN-14
compat: LiveCode, OpenXTalk
platforms: all
---

# armed

Whether a button shows itself armed, as a menu item does under the pointer; with `autoArm` true it is armed while the pointer is over it. Applies to: buttons.

## Syntax

```syntax
set the armed of <object> to <value>
get the armed of <object>
```

## Description

An armed button shows a fill in the highlight color when `armFill` is true, and a border when `armBorder` is true (as at first). `autoArm` (false at first) arms it while the pointer is over it, for buttons used as menu items.

## Examples

```xtalk
create stack "Try armed"
go stack "Try armed"
create button "One"
set the armFill of button "One" to true
set the armed of button "One" to true
put the armed of button "One" && the armFill of button "One" && the armBorder of button "One"
```

```output
true true true
```

## Related

[`hilite`](hilite.property.md)
