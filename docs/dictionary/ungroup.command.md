---
name: ungroup
type: command
layer: object model
status: built
synonyms:
rules: GRP-2
compat: LiveCode
platforms: all
---

# ungroup

Puts a group's controls back on the card, and deletes the group.

## Syntax

```syntax
ungroup
ungroup <group>
```

## Description

Without a group, it ungroups what is selected, and selects the controls. The controls of a group that several cards share stay on the current card only.

## Examples

```xtalk
create button "A"
group button "A"
ungroup group 1
put the number of groups
```

```output
0
```

## Related

[`group`](group.command.md)
