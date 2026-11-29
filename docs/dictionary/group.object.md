---
name: group
type: object
layer: object model
status: built
synonyms: groups
rules:
compat: HyperCard, LiveCode
platforms: all
---

# group

A group: parts kept together, which can be placed on a card or a background.

## Syntax

```syntax
group <number or name>
group id <id> [of stack <stack>]
<ordinal> group
group <n> of <object>
```

## Examples

```xtalk
create group "G"
create button "In" in group "G"
put the number of buttons of group "G"
```

```output
1
```

## Related

[`create`](create.command.md), [`delete`](delete.command.md)
