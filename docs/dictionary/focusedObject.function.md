---
name: focusedObject
type: function
layer: engine, backend
status: built
synonyms:
rules: EVT-20
compat: LiveCode, OpenXTalk
platforms: all
---

# focusedObject

The long id of the control that has the keyboard focus.

## Syntax

```syntax
the focusedObject
```

## Description

The page tells the engine as the focus moves from control to control; [`focus`](focus.command.md) moves it too. With no control focused it is the field where text is selected, and with none of those the current card, as in OpenXTalk. `focus on nothing` and `select empty` take the focus away.

## Examples

```xtalk
create button "OK"
focus on button "OK"
put the short name of the focusedObject
```

```output
OK
```

## Related

[`focus`](focus.command.md), [`selectedField`](selectedText.function.md)
