---
name: sharedBehavior
type: property
layer: object model
status: built
synonyms:
rules: OBJ-33
compat: LiveCode
platforms: all
---

# sharedBehavior

Whether a group can be on several cards. Applies to: groups.

## Syntax

```syntax
the sharedBehavior of <group>
set the sharedBehavior of <group> to <value>
```

## Description

A shared group belongs to the stack, so deleting a card doesn't delete it. A group inside another group can't be shared. To set it to false, the group must be on exactly one card.

## Examples

```xtalk
create group "Nav"
put the sharedBehavior of group "Nav"
set the sharedBehavior of group "Nav" to true
put the sharedBehavior of group "Nav"
```

```output
false
true
```

## Related

[`place`](place.command.md), [`backgroundBehavior`](backgroundBehavior.property.md)
