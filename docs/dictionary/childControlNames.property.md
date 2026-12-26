---
name: childControlNames
type: property
layer: object model
status: built
synonyms:
rules: OBJ-47
compat: LiveCode, OpenXTalk
platforms: all
---

# childControlNames

The short names of the controls right on a card or in a group, from the back, one a line. Read-only.

## Syntax

```syntax
the childControlNames of <card>
the childControlNames of <group>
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
put the childControlNames of this card
```

```output
Pair
Note
```

## Related

[`childControlIDs`](childControlIDs.property.md), [`controlNames`](controlNames.property.md)
