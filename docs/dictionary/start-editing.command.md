---
name: start editing
type: command
layer: core syntax, engine
status: partial
synonyms: stop editing
rules: EDT-1, EDT-2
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

Partial: OpenXTalk also shows only the group meanwhile; here everything stays in view.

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
