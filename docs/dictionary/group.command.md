---
name: group
type: command
layer: object model
status: built
synonyms:
rules: GRP-1
compat: LiveCode
platforms: all
---

# group

Puts controls into a new group.

## Syntax

```syntax
group
group <object> and <object>
```

## Description

The controls must be on the same card, or in the same group. Without any, it groups what is selected, and selects the group. `it` is the new group.

## Examples

```xtalk
create button "A"
create button "B"
group button "A" and button "B"
put the number of buttons of group 1
```

```output
2
```

## Related

[`ungroup`](ungroup.command.md), [`group`](group.object.md)
