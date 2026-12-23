---
name: hoverIcon
type: property
layer: object model, backend
status: built
synonyms: showIcon
rules: BTN-9
compat: LiveCode, OpenXTalk
platforms: all
---

# hoverIcon

The icon a button shows while the pointer is over it, by image id; 0 is none. Applies to: buttons.

## Syntax

```syntax
set the hoverIcon of <object> to <value>
get the hoverIcon of <object>
```

## Description

Shown in place of the [`icon`](icon.property.md) while the pointer is over the button and it isn't pressed. `the showIcon` says whether any icon shows: it follows the icon (true once one is set) until a script sets it.

## Examples

```xtalk
create stack "Try hoverIcon"
go stack "Try hoverIcon"
create button "One"
set the hoverIcon of button "One" to 2
put the hoverIcon of button "One"
```

```output
2
```

## Related

[`icon`](icon.property.md), [`iconGravity`](iconGravity.property.md)
