---
name: showHilite
type: property
layer: object model
status: built
synonyms:
rules: BTN-18
compat: LiveCode, OpenXTalk
platforms: all
---

# showHilite

Whether a checkbox or radio button shows its box or circle only while it is hilited: false at first. Applies to: buttons.

## Syntax

```syntax
the showHilite of <button>
set the showHilite of <button> to <value>
```

## Description

With it true, a checkbox that is off is only its label. Other styles of button keep the setting and draw the same.

## Examples

```xtalk
create button "Agree"
set the style of button "Agree" to "checkbox"
set the showHilite of button "Agree" to true
put the showHilite of button "Agree"
```

```output
true
```

## Related

[`hilite`](hilite.property.md), [`style`](style.property.md)
