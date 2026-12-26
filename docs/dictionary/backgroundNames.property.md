---
name: backgroundNames
type: property
layer: object model
status: built
synonyms:
rules: OBJ-47
compat: LiveCode, OpenXTalk
platforms: all
---

# backgroundNames

The short names of a stack's or a card's groups that are backgrounds, from the back, one a line. Read-only.

## Syntax

```syntax
the backgroundNames of <stack>
the backgroundNames of <card>
```

## Description

A group is one once its `backgroundBehavior` is true. `backgroundNames` and `sharedGroupNames` list the same groups, as do `backgroundIDs` and `sharedGroupIDs`.

## Examples

```xtalk
create button "A"
create button "B"
group button "A" and button "B"
set the name of group 1 to "Pair"
create field "Note"
set the backgroundBehavior of group "Pair" to true
put the backgroundNames of this stack
```

```output
Pair
```

## Related

[`backgroundIDs`](backgroundIDs.property.md), [`sharedGroupNames`](sharedGroupNames.property.md), [`groupNames`](groupNames.property.md)
