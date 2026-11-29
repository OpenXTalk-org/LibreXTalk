---
name: returnKey
type: message
layer: object model, backend
status: built
synonyms:
rules: KEY-2
compat: HyperCard, LiveCode
platforms: all
---

# returnKey

Sent to the current card when Return is pressed outside any field. (In a field, Return sends `returnInField`.)

## Syntax

```syntax
on returnKey
  <statements>
end returnKey
```

## Examples

```xtalk
set the script of this card to "on returnKey; put pressed; end returnKey"
send returnKey to this card
```

```output
pressed
```

## Related

[`returnInField`](returnInField.message.md), [`arrowKey`](arrowKey.message.md)
