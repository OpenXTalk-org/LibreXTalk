---
name: background
type: object
layer: object model
status: built
synonyms: bkgnd, bg, backgrounds, bkgnds, bgs
rules: OBJ-30
compat: HyperCard, LiveCode
platforms: all
---

# background

A background: the layout cards share. Parts on it appear on every card that uses it.

## Syntax

```syntax
background <number or name>
background id <id> [of stack <stack>]
<ordinal> background
background <n> of <object>
```

## Description

`bg field 1` is a field on the background, and `card field 1` one on the card (OBJ-30). `the number of bg fields` counts them. Without the prefix, a number means a control on the card, and a name is looked for on the card first, then on the background. `the HCAddressing` of the stack changes that.

## Examples

```xtalk
put the number of backgrounds
```

```output
1
```

## Related

[`create`](create.command.md), [`HCAddressing`](HCAddressing.property.md), [`delete`](delete.command.md)
