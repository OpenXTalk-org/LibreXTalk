---
name: preOpenBackground
type: message
layer: object model
status: built
synonyms:
rules: WIN-13
compat: HyperCard, LiveCode
platforms: all
---

# preOpenBackground

Sent to a card whose background is about to be seen, before `openBackground`.

## Syntax

```syntax
on preOpenBackground [<backgroundID>]
  <statements>
end preOpenBackground
```

## Description

The parameter is the background's id. Use it to change how the background looks.

## Examples

```xtalk
create stack "Other"
set the script of background 1 of stack "Other" to "on preOpenBackground; put soon; end preOpenBackground"
close stack "Other"
go stack "Other"
```

```output
soon
```

## Related

[`openBackground`](openBackground.message.md), [`preOpenCard`](preOpenCard.message.md)
