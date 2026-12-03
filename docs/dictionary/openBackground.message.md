---
name: openBackground
type: message
layer: object model
status: built
synonyms:
rules: WIN-13
compat: HyperCard, LiveCode
platforms: all
---

# openBackground

Sent to a card when its background opens: when its stack opens, or when the card before it had another background.

## Syntax

```syntax
on openBackground [<backgroundID>]
  <statements>
end openBackground
```

## Description

The parameter is the background's id. Going between cards with the same background doesn't send it. It comes after `openStack` and before `openCard`.

## Examples

```xtalk
create stack "Other"
set the script of background 1 of stack "Other" to "on openBackground; put welcome; end openBackground"
close stack "Other"
go stack "Other"
```

```output
welcome
```

## Related

[`closeBackground`](closeBackground.message.md), [`openCard`](openCard.message.md), [`openStack`](openStack.message.md)
