---
name: menuLines
type: property
layer: object model, backend
status: built
synonyms: 
rules: BTN-13, MNU-32, MNU-33
compat: LiveCode, OpenXTalk
platforms: all
---

# menuLines

How many items an option menu or a combo box shows before it scrolls. Applies to: menu buttons (5 at first).

## Syntax

```syntax
set the menuLines of <object> to <value>
get the menuLines of <object>
```

## Description

Only a button whose [`menuMode`](menuMode.property.md) is `option` or `comboBox` uses it, as in OpenXTalk; other menus show all their items, and scroll only when they are taller than the window. A menu that scrolls has an arrow at the edge there are more items past; hold the mouse on it to scroll.

In the Mac app, menus are the system's own, as long as the screen allows, and `menuLines` changes nothing there.

## Examples

```xtalk
create stack "Try menuLines"
go stack "Try menuLines"
create button "One"
set the menuLines of button "One" to 8
put the menuLines of button "One"
```

```output
8
```

## Related

[`menuMode`](menuMode.property.md)
