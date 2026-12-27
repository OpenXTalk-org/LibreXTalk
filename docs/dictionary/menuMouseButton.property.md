---
name: menuMouseButton
type: property
layer: object model, backend
status: built
synonyms:
rules: BTN-20
compat: LiveCode, OpenXTalk
platforms: all
---

# menuMouseButton

Which mouse button opens a menu button's menu. Applies to: buttons (0 at first).

## Syntax

```syntax
set the menuMouseButton of <button> to 0 | 1 | 2 | 3
get the menuMouseButton of <button>
```

## Description

0 is any button; 1 is the left one, 2 the middle one, and 3 the right one, or Control-click on a Mac. The keyboard opens the menu whichever it is. A combo box, and a button with tabs, don't use it.

## Examples

```xtalk
create button "Tools"
set the style of button "Tools" to "menu"
set the menuMouseButton of button "Tools" to 3
put the menuMouseButton of button "Tools"
```

```output
3
```

## Related

[`menuMode`](menuMode.property.md), [`popup`](popup.command.md)
