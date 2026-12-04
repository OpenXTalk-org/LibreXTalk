---
name: background
type: object
layer: object model
status: built
synonyms: bkgnd, bg, backgrounds, bkgnds, bgs
rules: OBJ-30, OBJ-33
compat: HyperCard, LiveCode
platforms: all
---

# background

A background: a group that several cards show, behind their own controls.

## Syntax

```syntax
background <number or name>
background id <id> [of stack <stack>]
<ordinal> background
background <n> of <object>
```

## Description

A background is a group whose `backgroundBehavior` is true (OBJ-33). `create background` makes one on the current card, and a new card gets the backgrounds of the card before it. A new stack has none. A card can have several; `this background` is the one at the back.

`bg field 1` is a field on the background, and `card field 1` one on the card (OBJ-30). `the number of bg fields` counts them. Without the prefix, a number means a control on the card, and a name is looked for on the card first, then on the background. `the HCAddressing` of the stack changes that.

## Examples

```xtalk
create background "Frame"
create button "Home" in background "Frame"
create card "Two"
put there is a button "Home"
```

```output
true
```

## Related

[`create`](create.command.md), [`place`](place.command.md), [`remove`](remove.command.md), [`backgroundBehavior`](backgroundBehavior.property.md), [`HCAddressing`](HCAddressing.property.md), [`delete`](delete.command.md)
