---
name: radioBehavior
type: property
layer: object model
status: built
synonyms:
rules: GRP-4
compat: LiveCode, OpenXTalk
platforms: all
---

# radioBehavior

Whether a group's radio buttons act as one set, so that only one of them is hilited at a time. Applies to: groups and backgrounds (true at first).

## Syntax

```syntax
set the radioBehavior of <group> to {true | false}
get the radioBehavior of <group>
```

## Description

When one of the group's buttons whose [`style`](style.property.md) is `radioButton` is hilited, by a click or by a script, the group's other radio buttons are turned off. Checkboxes and other buttons in the group are left alone, and so are radio buttons outside it. For a set of checkboxes that turn one another off, give them the same [`family`](family.property.md).

## Examples

```xtalk
create group "Size"
create button "Small" in group "Size"
create button "Large" in group "Size"
set the style of button "Small" to "radioButton"
set the style of button "Large" to "radioButton"
set the hilite of button "Small" to true
set the hilite of button "Large" to true
put the hilite of button "Small" && the hilite of button "Large"
```

```output
false true
```

## Related

[`hilitedButton`](hilitedButton.property.md), [`family`](family.property.md), [`hilite`](hilite.property.md)
