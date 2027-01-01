---
name: start editing
type: command
layer: core syntax, engine
status: built
synonyms: stop editing
rules: EDT-1, EDT-2, EDT-3, EDT-4
compat: LiveCode, OpenXTalk
platforms: all
---

# start editing

Puts new parts in a group, until `stop editing`.

## Syntax

```syntax
start editing <group>
stop editing [<group>]
```

## Description

Until `stop editing`, a part made or pasted on a card that has the group goes in the group. On a card without it, parts go on the card. [`the editBackground`](editBackground.property.md) of the stack is true meanwhile.

Meanwhile only what is in the group is shown, and can be selected with the Pointer tool, each part by itself. The group doesn't cut its parts off at its rect or scroll them, so those out of sight in a scrolling group can be reached; a dashed outline shows where its rect is. Other cards that don't have the group look as they always do.

In the IDE, a right click on a group has Edit Group, and Stop Editing Group while it is edited. Unlike OpenXTalk, the group's own fonts and colors go on showing in its parts.

## Examples

```xtalk
create group "Tools"
start editing group "Tools"
create button "Pen"
stop editing
put the short name of the owner of button "Pen"
```

```output
Tools
```

## Related

[`editBackground`](editBackground.property.md), [`group`](group.command.md)
