---
name: family
type: property
layer: object model, backend
status: built
synonyms: 
rules: BTN-11
compat: HyperCard, LiveCode, OpenXTalk
platforms: all
---

# family

A number that makes buttons act as one set: turning one's hilite on turns the others' off. Applies to: buttons (0, none, at first).

## Syntax

```syntax
set the family of <object> to <value>
get the family of <object>
```

## Description

Buttons with the same family on the same card or background form a set, as radio buttons do: a click on one with `autoHilite` true hilites it and stays hilited, and setting any one's hilite to true by script sets the others' to false, as in OpenXTalk. HyperCard 2 has the same property.

## Examples

```xtalk
create stack "Try family"
go stack "Try family"
create button "One"
set the family of button "One" to 1
set the hilite of button "One" to true
put the hilite of button "One"
```

```output
true
```

## Related

[`hilite`](hilite.property.md), [`autoHilite`](autoHilite.property.md), [`radioBehavior`](radioBehavior.property.md)
