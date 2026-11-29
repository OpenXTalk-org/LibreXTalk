---
name: doMenu
type: command
layer: object model, standard library
status: built
synonyms:
rules: MNU-9, MNU-14
compat: HyperCard
platforms: all
---

# doMenu

Chooses a menu item from a script, as if the person had.

## Syntax

```syntax
doMenu <item> [, <menu>]
```

## Description

If no menu has the item (or it is disabled), only the `doMenu` message is sent, so a stack's own `doMenu` handler can carry it out. The standard library's handler carries out HyperCard's Go-menu items (Next, Prev, First, Last, New Card).

## Examples

```xtalk
create card "Two"
go first card
doMenu "Next"
put the short name of this card
```

```output
Two
```

## Related

[`doMenu`](doMenu.message.md), [`menuPick`](menuPick.message.md)
