---
name: openCard
type: message
layer: object model
status: built
synonyms:
rules: WIN-12
compat: HyperCard, LiveCode
platforms: all
---

# openCard

Sent to a card when it becomes the current card.

## Syntax

```syntax
on openCard
  <statements>
end openCard
```

## Examples

```xtalk
create card "Two"
set the script of card "Two" to "on openCard; put arrived; end openCard"
go first card
go card "Two"
```

```output
arrived
```

## Related

[`preOpenCard`](preOpenCard.message.md), [`closeCard`](closeCard.message.md), [`go`](go.command.md)
