---
name: relayer
type: command
layer: object model
status: built
synonyms:
rules: LYR-1
compat: LiveCode, OpenXTalk
platforms: all
---

# relayer

Moves a control in front of or behind another, or to the front or back of a card or group.

## Syntax

```syntax
relayer <control> before|after <control>
relayer <control> before|after layer <number>
relayer <control> to front of|to back of <card or group>
```

## Description

`before` puts the control just behind the other one, `after` just in front of it, as layers are numbered from the back. The control goes into the card or group the other one is in, so this moves controls into and out of groups, which setting [`the layer`](layer.property.md) doesn't. After a group is in front of all it holds. `layer 3` is the control at that layer of the same card.

`to front of` and `to back of` go inside a card or a group. `the owner of button "Go"` names what holds a control.

Both must be on the same card: moving to another card is an error, and so are a group moved into itself and a shared group moved into another group. A shared group keeps its place on the other cards. A field moved out of one takes the text it has on this card, and leaves the other cards; moved into one, it is on every card that shows the group, and the others have no text for it yet.

[`undo`](undo.command.md) doesn't take it back, as it doesn't setting the layer. It is a command only when this shape follows, so a handler named `relayer` still works.

## Examples

```xtalk
create button "One"
create button "Two"
create button "Three"
relayer button "Three" before button "Two"
put the short name of button 2
group button "One" and button "Three"
relayer button "Two" to back of last group
put the short name of button 1 && the number of buttons of last group
```

```output
Three
Two 3
```

## Related

[`layer`](layer.property.md), [`group`](group.command.md), [`owner`](owner.property.md)
