---
name: menuHistory
type: property
layer: object model
status: built
synonyms:
rules: MNU-2, MNU-12
compat: LiveCode
platforms: all
---

# menuHistory

The line number of the item chosen last. Setting it chooses that item and sends `menuPick`. Applies to: buttons.

## Syntax

```syntax
the menuHistory of <object>
set the menuHistory of <object> to <value>
```

## Examples

```xtalk
create button "S"
set the style of button "S" to "menu"
set the menuMode of button "S" to "option"
set the text of button "S" to "Small" & return & "Large"
set the menuHistory of button "S" to 2
put the label of button "S"
```

```output
Large
```

## Related

[`menuPick`](menuPick.message.md)
