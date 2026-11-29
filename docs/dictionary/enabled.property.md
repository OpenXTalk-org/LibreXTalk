---
name: enabled
type: property
layer: object model
status: built
synonyms:
rules:
compat: HyperCard, LiveCode
platforms: all
---

# enabled

Whether the control can be used; also a menu's or menu item's. Applies to: buttons, fields, scrollbars, menus.

## Syntax

```syntax
the enabled of <object>
set the enabled of <object> to <value>
```

## Examples

```xtalk
create button "B"
set the enabled of button "B" to false
put the enabled of button "B"
```

```output
false
```

## Related

[`enable`](enable.command.md)
