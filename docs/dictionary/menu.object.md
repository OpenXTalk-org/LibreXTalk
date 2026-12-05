---
name: menu
type: object
layer: object model
status: built
synonyms: menuItem
rules: MNU-5 to MNU-11, MNU-18 to MNU-20
compat: HyperCard
platforms: all
---

# menu

A menu by name, as in HyperCard: a menu button in the stack's menubar group.

## Syntax

```syntax
menu <name>
menuItem <item> of menu <name>
there is [not] a menu <name>
there is a menuItem <item> in menu <name>
put <items> into menu <name> with menuMsg <messages>
```

## Description

`create menu` makes the menu button, and the menubar group if needed.

`menu "Tools"` as a value is its items, one per line (MNU-20). `there is a menu` and `there is a menuItem ... in menu ...` ask about the menubar's menus (MNU-19); HyperCard's own menus, such as Edit and Font, exist only if the stack or the page makes them. `with menuMsg` is HyperCard's spelling of `with menuMessages` (MNU-18).

## Examples

```xtalk
create menu "Tools"
put "Draw,Erase" into menu "Tools"
put the number of menuItems of menu "Tools"
put the menus
put line 2 of menu "Tools"
put there is a menuItem "Draw" in menu "Tools"
```

```output
2
Tools
Erase
true
```

## Related

[`create`](create.command.md), [`doMenu`](doMenu.command.md), [`menuPick`](menuPick.message.md)
