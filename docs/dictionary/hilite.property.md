---
name: hilite
type: property
layer: object model
status: built
synonyms: highlight, highlighted, hilited, highlite, hilight, hilighted, highlited
rules: PRP-8, SYN-4
compat: HyperCard, LiveCode
platforms: all
---

# hilite

Whether a button is hilited: a checkbox checked, a radio button on. Applies to: buttons.


Every spelling OpenXTalk accepts is the same property: `highlight`, `highlite`, `hilight`, `hilited`, `highlighted`, `hilighted`, `highlited` (SYN-4).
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
