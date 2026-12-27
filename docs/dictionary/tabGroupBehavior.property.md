---
name: tabGroupBehavior
type: property
layer: object model, backend
status: built
synonyms:
rules: GRP-8
compat: LiveCode, OpenXTalk
platforms: all
---

# tabGroupBehavior

Whether the Tab key stops once in a group, and the arrow keys go from field to field in it. Applies to: groups and backgrounds (false at first).

## Syntax

```syntax
set the tabGroupBehavior of <group> to true | false
get the tabGroupBehavior of <group>
```

## Description

Tab goes to the group's first unlocked field, and from any field in it to the next one outside. Right and Down go to the next field of the group, Left and Up to the one before, going round at the ends; so the arrows don't move the caret in these fields. The field gets `arrowKey` first, and a handler that keeps it stops the move.

The page decides Tab's order itself for controls other than fields and combo boxes; they aren't part of this yet.

## Examples

```xtalk
create group "Address"
set the tabGroupBehavior of group "Address" to true
put the tabGroupBehavior of group "Address"
```

```output
true
```

## Related

[`tabKey`](tabKey.message.md), [`arrowKey`](arrowKey.message.md)
