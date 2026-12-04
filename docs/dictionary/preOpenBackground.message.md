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

Only cards with a background get it, once for each one that changes (OBJ-33). The parameter is the background's id. Use it to change how the background looks.

## Examples

```xtalk
create stack "Other"
create background "Frame"
set the script of background 1 of stack "Other" to "on preOpenBackground; put soon; end preOpenBackground"
close stack "Other"
go stack "Other"
```

```output
soon
```

## Related

[`openBackground`](openBackground.message.md), [`preOpenCard`](preOpenCard.message.md)
