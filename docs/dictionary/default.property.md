---
name: default
type: property
layer: object model
status: partial
synonyms:
rules: BTN-6
compat: LiveCode
platforms: all
---

# default

Whether a button is the default one, the choice a dialog suggests. Applies to: buttons.

## Syntax

```syntax
the default of <button>
set the default of <button> to true | false
```

## Description

A button whose default is true, or whose [`style`](style.property.md) is `default`, is drawn with a heavy rounded ring around it, a small gap away, as classic Mac OS and HyperCard drew the default button (BTN-6). The ring is in the button's text color, so it shows in a dark theme too, and it takes no room: the button keeps its rect. Not yet: in OpenXTalk, pressing Return when no field has the focus sends `mouseUp` to the default button; here it doesn't.

## Examples

```xtalk
create button "OK"
set the default of button "OK" to true
put the default of button "OK"
```

```output
true
```

## Related

[`style`](style.property.md)
