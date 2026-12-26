---
name: groupNames
type: property
layer: object model
status: built
synonyms:
rules: OBJ-47
compat: LiveCode, OpenXTalk
platforms: all
---

# groupNames

The short names of the groups on a card, from the back, one a line. Read-only.

## Syntax

```syntax
the groupNames of <card>
```

## Description

Backgrounds are among them; groups inside other groups aren't.

## Examples

```xtalk
create button "A"
create button "B"
group button "A" and button "B"
set the name of group 1 to "Pair"
create field "Note"
put the groupNames of this card
```

```output
Pair
```

## Related

[`groupIDs`](groupIDs.property.md), [`backgroundNames`](backgroundNames.property.md), [`controlNames`](controlNames.property.md)
