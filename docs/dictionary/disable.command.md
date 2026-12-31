---
name: disable
type: command
layer: object model
status: built
synonyms:
rules: MNU-7, ENB-1
compat: HyperCard, LiveCode
platforms: all
---

# disable

Disables an object, a menu, or a menu item.

## Syntax

```syntax
disable <object>
disable menu <name>
disable menuItem <item> of menu <name>
```

## Description

`disable button "OK"` sets the button's [`enabled`](enabled.property.md) to false (ENB-1). A disabled object is dimmed and doesn't answer the mouse or the keyboard.

## Examples

```xtalk
create menu "Edit"
put "Cut,Copy" into menu "Edit"
disable menuItem 1 of menu "Edit"
put the text of button "Edit" of group "Menubar"
```

```output
(Cut
Copy
```

## Related

[`enable`](enable.command.md)
