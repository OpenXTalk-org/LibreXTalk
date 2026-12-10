---
name: autoHilite
type: property
layer: object model
status: built
synonyms:
rules: LFD-4
compat: HyperCard, LiveCode
platforms: all
---

# autoHilite

Whether a button answers a click by itself: true for every new button, as in HyperCard and LiveCode. Applies to: buttons.

A push button (any style but checkbox, radio button, or menu) shows itself pressed while the mouse is down on it, drawn in its hilite color; `the hilite` itself is not changed. Clicking a checkbox turns its hilite on or off, and clicking a radio button turns its hilite on. Set it to false for a button whose script draws its own pressed look or sets the hilite itself.

## Syntax

```syntax
the autoHilite of <object>
set the autoHilite of <object> to <value>
```

Of a [list field](listBehavior.property.md), false means clicks choose no lines.

## Examples

```xtalk
create button "B"
put the autoHilite of button "B"
```

```output
true
```
