---
name: hilitedButton
type: property
layer: object model
status: built
synonyms: hilitedButtonId, hilitedButtonName
rules: GRP-5
compat: LiveCode, OpenXTalk
platforms: all
---

# hilitedButton

Which of a group's buttons is hilited: its number among the group's buttons, from the back; 0 when none is. Applies to: groups and backgrounds.

## Syntax

```syntax
set the hilitedButton of <group> to <number>
get the hilitedButton of <group>
set the hilitedButtonId of <group> to <id>
set the hilitedButtonName of <group> to <name>
```

## Description

Setting it hilites that button and turns the group's other buttons off; 0 turns them all off. `the hilitedButtonId` is the button's id (0 for none) and `the hilitedButtonName` its name (empty for none); both can be set the same way. A number, id, or name the group has no button for is an error.

## Examples

```xtalk
create group "Size"
create button "Small" in group "Size"
create button "Large" in group "Size"
set the hilitedButton of group "Size" to 2
put the hilitedButton of group "Size" && the hilitedButtonName of group "Size"
```

```output
2 Large
```

## Related

[`radioBehavior`](radioBehavior.property.md), [`hilite`](hilite.property.md)
