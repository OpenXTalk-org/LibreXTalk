---
name: doMenu
type: command
layer: object model, standard library
status: built
synonyms:
rules: MNU-9, MNU-14, MNU-17, CPY-8
compat: HyperCard
platforms: all
---

# doMenu

Chooses a menu item from a script, as if the person had.

## Syntax

```syntax
doMenu <item> [, <menu>]
doMenu <words of the item's name> [, <menu>]
```

## Description

As HyperCard stacks write it, the item may be its name in plain words, up to the end of the line, a comma, or `else`, and may end in dots: `doMenu Copy Button`, `doMenu Find...` (MNU-17).

If no menu has the item (or it is disabled), or the named menu doesn't exist, only the `doMenu` message is sent, so a stack's own `doMenu` handler can carry it out. The standard library's handler carries out HyperCard's Go-menu items (Next, Prev, First, Last, New Card), and its Edit-menu items that name what they act on: Cut, Copy, Paste, or Clear, with Text, Button, Field, or Card, and Delete Card (CPY-8). `doMenu "Copy Text"` is how HyperCard scripts reach the clipboard. With nothing of that kind selected or on the clipboard, they do nothing.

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
