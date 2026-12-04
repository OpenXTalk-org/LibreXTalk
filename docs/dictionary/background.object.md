---
name: background
type: object
layer: object model
status: built
synonyms: bkgnd, bg, backgrounds, bkgnds, bgs
rules: OBJ-30, OBJ-33, OBJ-34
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

A background is a group whose `backgroundBehavior` is true (OBJ-33). `create background` makes one on the current card, and a new card gets the backgrounds of the card before it. A new stack has none. A card can have several; `this background` is the one at the back. As in OpenXTalk, `background` also finds an ordinary group that isn't inside another one (OBJ-34).

`bg field 1` is a field on the background, and `card field 1` one on the card (OBJ-30). `the number of bg fields` counts them. Without the prefix, numbers, counts, and names take every control on the card in layer order, from the back, with those in groups and backgrounds (OBJ-34). `the HCAddressing` of the stack changes that.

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
