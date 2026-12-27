---
name: titleWidth
type: property
layer: object model, backend
status: built
synonyms: labelWidth
rules: BTN-21
compat: HyperCard 2, LiveCode, OpenXTalk
platforms: all
---

# titleWidth

How many pixels at the left of a menu button show its name, as a title beside the menu. Applies to: buttons (0 at first).

## Syntax

```syntax
set the titleWidth of <button> to <pixels>
get the titleWidth of <button>
```

## Description

An option menu or a combo box shows its choice, so the title says what the choice is for. The room is taken from the button's own width: make the button wider to fit both. Nothing is drawn in it while the [`showName`](showName.property.md) is false. Other buttons keep the number and don't use it.

## Examples

```xtalk
create button "Size"
set the style of button "Size" to "menu"
set the menuMode of button "Size" to "option"
set the text of button "Size" to "Small" & return & "Large"
set the titleWidth of button "Size" to 50
put the titleWidth of button "Size"
```

```output
50
```

## Related

[`menuMode`](menuMode.property.md), [`label`](label.property.md)
