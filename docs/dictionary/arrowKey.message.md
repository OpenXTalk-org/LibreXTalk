---
name: arrowKey
type: message
layer: object model, standard library, backend
status: built
synonyms:
rules: KEY-2, KEY-3
compat: HyperCard, LiveCode
platforms: all
---

# arrowKey

Sent to the current card when an arrow key is pressed outside any field, with `left`, `right`, `up`, or `down`.

## Syntax

```syntax
on arrowKey pWhich
  <statements>
end arrowKey
```

## Description

If no handler takes it, the standard library's does what HyperCard did: left and right go to the previous and next card, wrapping around; up and down are passed on. A stack that wants the arrows for itself handles `arrowKey` and doesn't pass it.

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
