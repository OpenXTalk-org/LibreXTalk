---
name: groupIDs
type: property
layer: object model
status: built
synonyms:
rules: OBJ-47
compat: LiveCode, OpenXTalk
platforms: all
---

# groupIDs

The ids of the groups on a card, from the back, one a line. Read-only.

## Syntax

```syntax
the groupIDs of <card>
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
put the number of lines of the groupIDs of this card
```

```output
1
```

## Related

[`groupNames`](groupNames.property.md), [`backgroundIDs`](backgroundIDs.property.md), [`controlIDs`](controlIDs.property.md)
