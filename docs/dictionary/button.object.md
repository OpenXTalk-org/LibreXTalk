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

By name, a button is also found inside the card's groups and on its background, nearest first. Numbers and counts mean the card's own parts. Asked of a stack (`button 1 of stack "Tools"`), a button is on that stack's current card, as in LiveCode (OBJ-25); this holds for every kind of control.

## Examples

```xtalk
create button "OK"
put button "OK"
```

```output
button id 3 of stack id 1
```

## Related

[`create`](create.command.md), [`delete`](delete.command.md)
