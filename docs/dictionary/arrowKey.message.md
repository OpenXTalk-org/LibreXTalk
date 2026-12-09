---
name: arrowKey
type: message
layer: object model, standard library, backend
status: built
synonyms:
rules: KEY-2, KEY-3, KEY-5
compat: HyperCard, LiveCode
platforms: all
---

# arrowKey

Sent to the current card when an arrow key is pressed outside any field, and to the field when one is being typed in, with `left`, `right`, `up`, or `down`.

## Syntax

```syntax
on arrowKey pWhich
  <statements>
end arrowKey
```

## Description

If no handler takes it, the standard library's does what HyperCard did: left and right go to the previous and next card, wrapping around; up and down are passed on. A stack that wants the arrows for itself handles `arrowKey` and doesn't pass it.

In a field (KEY-5) the caret moves as usual when the message is passed, and the standard library passes it, so the arrows don't change cards while someone types; a field's handler that doesn't pass it keeps the caret where it was. The Message Box's Command line uses up and down for the lines typed before (MSG-10).

## Examples

```xtalk
create card "Two"
go first card
send "arrowKey right" to this card
put the short name of this card
```

```output
Two
```

## Related

[`keyDown`](keyDown.message.md), [`returnKey`](returnKey.message.md), [`go`](go.command.md)
