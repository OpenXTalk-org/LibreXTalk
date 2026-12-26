---
name: childControlIDs
type: property
layer: object model
status: built
synonyms:
rules: OBJ-47
compat: LiveCode, OpenXTalk
platforms: all
---

# childControlIDs

The ids of the controls right on a card or in a group, from the back, one a line. Read-only.

## Syntax

```syntax
the childControlIDs of <card>
the childControlIDs of <group>
```

## Description

A group counts as one control; what is in it isn't listed. `controlNames` and `controlIDs` list those too.

## Examples

```xtalk
create button "A"
create button "B"
group button "A" and button "B"
set the name of group 1 to "Pair"
create field "Note"
put the number of lines of the childControlIDs of this card
```

```output
2
```

## Related

[`childControlNames`](childControlNames.property.md), [`controlIDs`](controlIDs.property.md)
