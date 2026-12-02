---
name: menuMode
type: property
layer: object model
status: built
synonyms:
rules: MNU-2
compat: LiveCode
platforms: all
---

# menuMode

How a menu button shows its menu: pulldown, popup, option, comboBox, tabbed, or cascade. Applies to: buttons.

In a web page a pulldown, option, or comboBox menu opens below the button; a popup opens where it was clicked; a cascade shows ▸ and opens to its right; tabbed shows its items as tabs.

## Syntax

```syntax
the menuMode of <object>
set the menuMode of <object> to <value>
```

## Examples

```xtalk
create button "M"
put the menuMode of button "M"
```

```output
pulldown
```
