---
name: enable
type: command
layer: object model
status: built
synonyms:
rules: MNU-7, ENB-1
compat: HyperCard, LiveCode
platforms: all
---

# enable

Enables an object, a menu, or a menu item.

## Syntax

```syntax
enable <object>
enable menu <name>
enable menuItem <item> of menu <name>
```

## Description

`enable button "OK"` sets the button's [`enabled`](enabled.property.md) to true (ENB-1). A disabled object is dimmed and doesn't answer the mouse or the keyboard.

## Examples

```xtalk
create menu "Edit"
put "Cut,Copy" into menu "Edit"
disable menuItem "Cut" of menu "Edit"
enable menuItem "Cut" of menu "Edit"
put the enabled of menuItem "Cut" of menu "Edit"
```

```output
true
```

## Related

[`disable`](disable.command.md)
