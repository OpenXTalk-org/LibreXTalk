---
name: remove
type: command
layer: object model
status: built
synonyms:
rules: OBJ-33
compat: LiveCode
platforms: all
---

# remove

Takes a group off a card, without deleting it.

## Syntax

```syntax
remove <group> from <card>
```

## Description

The group stays in the stack, so `place` can put it on a card again. `delete` removes it from every card.

## Examples

```xtalk
create background "Nav"
remove background "Nav" from card 1
put there is a group "Nav"
put there is a background "Nav"
```

```output
false
true
```

## Related

[`place`](place.command.md), [`delete`](delete.command.md), [`background`](background.object.md)
