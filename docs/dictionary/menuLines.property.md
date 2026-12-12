---
name: menuLines
type: property
layer: object model, backend
status: built
synonyms: 
rules: BTN-13
compat: LiveCode, OpenXTalk
platforms: all
---

# menuLines

How many items a menu button's menu shows before it scrolls. Applies to: menu buttons (5 at first).

## Syntax

```syntax
set the menuLines of <object> to <value>
get the menuLines of <object>
```

## Description

Once set, the menu shows that many items and scrolls for the rest; until then it shows them all, as before.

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
