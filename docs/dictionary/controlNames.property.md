---
name: controlNames
type: property
layer: object model
status: built
synonyms:
rules: OBJ-47
compat: LiveCode, OpenXTalk
platforms: all
---

# controlNames

The short names of every control on a card or in a group, those in its groups included, from the back, one a line. Read-only.

## Syntax

```syntax
the controlNames of <card>
the controlNames of <group>
```

## Description

A group comes just before what it holds.

## Examples

```xtalk
create button "A"
create button "B"
group button "A" and button "B"
set the name of group 1 to "Pair"
create field "Note"
put the controlNames of this card
```

```output
Pair
A
B
Note
```

## Related

[`controlIDs`](controlIDs.property.md), [`childControlNames`](childControlNames.property.md)
