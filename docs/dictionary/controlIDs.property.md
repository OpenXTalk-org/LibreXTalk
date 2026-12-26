---
name: controlIDs
type: property
layer: object model
status: built
synonyms:
rules: OBJ-47
compat: LiveCode, OpenXTalk
platforms: all
---

# controlIDs

The ids of every control on a card or in a group, those in its groups included, from the back, one a line. Read-only.

## Syntax

```syntax
the controlIDs of <card>
the controlIDs of <group>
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
put the number of lines of the controlIDs of this card
```

```output
4
```

## Related

[`controlNames`](controlNames.property.md), [`childControlIDs`](childControlIDs.property.md)
