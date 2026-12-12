---
name: iconGravity
type: property
layer: object model, backend
status: built
synonyms: 
rules: BTN-10
compat: LiveCode, OpenXTalk
platforms: all
---

# iconGravity

Where a button's icon sits against its label. Applies to: buttons.

## Syntax

```syntax
set the iconGravity of <object> to <value>
get the iconGravity of <object>
```

## Description

Empty (as at first) or `top` puts the icon above the label; `bottom` below it; `left` and `right` beside it.

## Examples

```xtalk
create stack "Try iconGravity"
go stack "Try iconGravity"
create button "One"
set the iconGravity of button "One" to "left"
put the iconGravity of button "One"
```

```output
left
```

## Related

[`icon`](icon.property.md)
