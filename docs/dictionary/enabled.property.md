---
name: enabled
type: property
layer: object model
status: built
synonyms: disabled
rules: PRT-17, DIS-1
compat: HyperCard, LiveCode
platforms: all
---

# enabled

Whether the control can be used; also a menu's or menu item's. Applies to: every control, and menus. `the disabled` is its opposite, as in OpenXTalk: setting one sets the other. A disabled control is drawn at half its strength, whatever its kind, and a disabled group dims everything in it.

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

```xtalk
create image "Pic"
set the disabled of image "Pic" to true
put the enabled of image "Pic" && the disabled of image "Pic"
```

```output
false true
```

## Related

[`enable`](enable.command.md)
