---
name: closeCard
type: message
layer: object model
status: built
synonyms:
rules:
compat: HyperCard, LiveCode
platforms: all
---

# closeCard

Sent to a card when another card is about to become current.

## Syntax

```syntax
on closeCard
  <statements>
end closeCard
```

## Examples

```xtalk
create card "Two"
go first card
set the script of this card to "on closeCard; put leaving; end closeCard"
go next card
```

```output
leaving
```

## Related

[`openCard`](openCard.message.md)
