---
name: grab
type: command
layer: core syntax, engine, backend
status: built
synonyms:
rules: EVT-21
compat: LiveCode, OpenXTalk
platforms: web
---

# grab

Makes a control follow the pointer until the mouse button is let go, so a person can drag it in Browse.

## Syntax

```syntax
grab <object>
```

## Description

Use it in a `mouseDown` handler, usually as `grab me`. While the button stays down the control moves with the pointer, and where it is let go becomes its `topLeft`. `mouseMove` is still sent as it moves, and the button's `mouseUp` comes on release. With the button already up it does nothing, and only a control can be grabbed. The word is a command only when an object follows, so a handler named `grab` still works. The terminal has no pointer, so there it does nothing.

## Examples

```xtalk
create button "Piece"
set the script of button "Piece" to "on mouseDown; grab me; end mouseDown"
put the number of lines of the script of button "Piece"
```

```output
1
```

## Related

[`mouseDown`](mouseDown.message.md), [`drag`](drag.command.md), [`dragData`](dragData.property.md)
