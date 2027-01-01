---
name: editBackground
type: property
layer: engine
status: built
synonyms: editBkgnd, editBg
rules: SET-6, EDT-2, EDT-3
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

Meanwhile only the parts of that background or group are shown, as in HyperCard and OpenXTalk; see [`start editing`](start-editing.command.md).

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
