---
name: hiliteBorder
type: property
layer: object model
status: built
synonyms:
rules: BTN-18
compat: LiveCode, OpenXTalk
platforms: all
---

# hiliteBorder

Whether a three-dimensional button looks pushed in while it is hilited: true at first. Applies to: buttons.

## Syntax

```syntax
the hiliteBorder of <button>
set the hiliteBorder of <button> to <value>
```

## Description

It changes only buttons whose `threeD` is true: false keeps the light edge at the top. A checkbox or radio button keeps the setting but draws no border for it.

## Examples

```xtalk
create button "Go"
put the hiliteBorder of button "Go"
```

```output
true
```

## Related

[`hilite`](hilite.property.md), [`threeD`](threeD.property.md), [`hiliteFill`](hiliteFill.property.md)
