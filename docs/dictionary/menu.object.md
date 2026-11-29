---
name: menu
type: object
layer: object model
status: built
synonyms: menuItem
rules: MNU-5 to MNU-11
compat: HyperCard
platforms: all
---

# menu

A menu by name, as in HyperCard: a menu button in the stack's menubar group.

## Syntax

```syntax
menu <name>
menuItem <item> of menu <name>
```

## Description

`create menu` makes the menu button, and the menubar group if needed.

## Examples

```xtalk
create menu "Tools"
put "Draw,Erase" into menu "Tools"
put the number of menuItems of menu "Tools"
put the menus
```

```output
2
Tools
```

## Related

[`create`](create.command.md), [`doMenu`](doMenu.command.md), [`menuPick`](menuPick.message.md)
