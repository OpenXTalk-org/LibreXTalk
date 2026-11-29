---
name: menuPick
type: message
layer: object model
status: built
synonyms:
rules: MNU-3, MNU-8
compat: LiveCode
platforms: all
---

# menuPick

Sent to a menu button when one of its items is chosen, with the item (`parent|child` for submenu items).

## Syntax

```syntax
on menuPick pItem
  <statements>
end menuPick
```

## Examples

```xtalk
create menu "Fun"
put "Hello,Bye" into menu "Fun"
set the script of button "Fun" of group "Menubar" to "on menuPick p; put picked && p; end menuPick"
doMenu "Bye"
```

```output
picked Bye
```

## Related

[`menuHistory`](menuHistory.property.md), [`doMenu`](doMenu.message.md)
