---
name: place
type: command
layer: object model
status: built
synonyms:
rules: OBJ-33
compat: LiveCode
platforms: all
---

# place

Puts a group on another card too.

## Syntax

```syntax
place <group> onto <card>
```

## Description

The group is then shared: each card shows the same one. A background goes behind the card's own controls, and any other group in front. The word `group` finds a group on the current card; `background` finds one anywhere in the stack.

## Examples

```xtalk
create group "Nav"
create card "Two"
put there is a group "Nav"
place group "Nav" of card 1 onto card 2
put there is a group "Nav"
```

```output
false
true
```

## Related

[`remove`](remove.command.md), [`background`](background.object.md)
