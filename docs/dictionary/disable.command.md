---
name: disable
type: command
layer: object model
status: built
synonyms:
rules: MNU-7
compat: HyperCard
platforms: all
---

# disable

Disables a menu or a menu item.

## Syntax

```syntax
disable menu <name>
disable menuItem <item> of menu <name>
```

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
