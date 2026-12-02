---
name: toolTip
type: property
layer: object model
status: built
synonyms:
rules: TIP-1
compat: LiveCode
platforms: all
---

# toolTip

The text shown when the pointer rests on a control, such as a hint about what a button does. Empty shows none. Applies to: buttons, fields, scrollbars, images, graphics, groups, and other controls.

In a web page, it is the element's hover title. Imported OpenXTalk and LiveCode stacks keep their tooltips.

## Syntax

```syntax
the toolTip of <object>
set the toolTip of <object> to <text>
```

## Examples

```xtalk
create button "Save"
set the toolTip of button "Save" to "Saves this card"
put the toolTip of button "Save"
```

```output
Saves this card
```

## Related

[`label`](label.property.md)
