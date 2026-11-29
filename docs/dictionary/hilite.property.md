---
name: hilite
type: property
layer: object model
status: built
synonyms: highlight, highlighted, hilited
rules: PRP-8
compat: HyperCard, LiveCode
platforms: all
---

# hilite

Whether a button is hilited: a checkbox checked, a radio button on. Applies to: buttons.

## Syntax

```syntax
the hilite of <object>
set the hilite of <object> to <value>
```

## Examples

```xtalk
create button "B"
set the highlight of button "B" to true
put the hilite of button "B"
```

```output
true
```
