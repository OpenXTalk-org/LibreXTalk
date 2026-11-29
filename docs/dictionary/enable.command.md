---
name: enable
type: command
layer: object model
status: built
synonyms:
rules: MNU-7
compat: HyperCard
platforms: all
---

# enable

Enables a menu or a menu item.

## Syntax

```syntax
enable menu <name>
enable menuItem <item> of menu <name>
```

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
