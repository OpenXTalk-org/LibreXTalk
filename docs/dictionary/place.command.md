---
name: place
type: command
layer: object model
status: built
synonyms:
rules: OBJ-29
compat: LiveCode
platforms: all
---

# place

Gives a card another background of its stack.

## Syntax

```syntax
place <background> onto <card>
```

## Description

A card has one background, so the new one takes the place of the old. (In LiveCode, a card can have several, and `place` adds one.)

## Examples

```xtalk
create background "Other"
place background "Other" onto card 1
put the short name of this background
```

```output
Other
```

## Related

[`background`](background.object.md), [`create`](create.command.md)
