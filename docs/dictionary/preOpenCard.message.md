---
name: preOpenCard
type: message
layer: object model
status: built
synonyms:
rules: WIN-12
compat: LiveCode
platforms: all
---

# preOpenCard

Sent to a card that is about to be seen, before `openCard`.

## Syntax

```syntax
on preOpenCard
  <statements>
end preOpenCard
```

## Description

Use it to change how the card looks.

## Examples

```xtalk
create card "Two"
set the script of card "Two" to "on preOpenCard; put soon; end preOpenCard"
go first card
go card "Two"
```

```output
soon
```

## Related

[`openCard`](openCard.message.md), [`preOpenStack`](preOpenStack.message.md)
