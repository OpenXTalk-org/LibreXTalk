---
name: editBackground
type: property
layer: engine
status: partial
synonyms: editBkgnd, editBg
rules: SET-6, EDT-2
compat: HyperCard, LiveCode, OpenXTalk
platforms: all
---

# editBackground

Whether new parts go on the background rather than the card. Applies to: stacks.

## Syntax

```syntax
the editBackground [of <stack>]
set the editBackground [of <stack>] to {true | false}
```

## Description

While it is true, a part made or pasted on the current card goes on the card's background, or in its first group when it has no background, so it shows on every card that has it. A card with neither keeps its new parts. A part made `in` something goes there as usual.

With no stack named, as HyperCard wrote it, it is the current stack's. [`start editing`](start-editing.command.md) also makes it true, for a group it names, and `stop editing` makes it false. It is false when a stack opens, and isn't saved.

Partial: HyperCard and OpenXTalk also show only the background meanwhile; here the card's own parts stay in view.

## Examples

```xtalk
create background
set the editBackground of this stack to true
create button "Home"
set the editBackground of this stack to false
create card
put there is a button "Home"
```

```output
true
```

## Related

[`start editing`](start-editing.command.md), [`background`](background.object.md), [`group`](group.command.md)
