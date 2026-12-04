---
name: button
type: object
layer: object model
status: built
synonyms: btn, buttons, btns
rules: OBJ-17
compat: HyperCard, LiveCode
platforms: all
---

# button

A button: a push button, checkbox, radio button, or menu, by its style.

## Syntax

```syntax
button <number or name>
button id <id> [of stack <stack>]
<ordinal> button
button <n> of <object>
```

## Description

Names, numbers, and counts take every button on the card in layer order, with those in groups and backgrounds (OBJ-34). A button's value is its `text`, which is its menu's items, one per line, and `put` changes it as it does a field's (BTN-3). Asked of a stack (`button 1 of stack "Tools"`), a button is on that stack's current card, as in LiveCode (OBJ-25); this holds for every kind of control.

## Examples

```xtalk
create button "Edit"
put "Cut" & return & "Copy" into button "Edit"
put line 2 of button "Edit"
```

```output
Copy
```

## Related

[`create`](create.command.md), [`delete`](delete.command.md)
