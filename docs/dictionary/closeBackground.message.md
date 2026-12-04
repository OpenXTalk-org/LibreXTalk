---
name: closeBackground
type: message
layer: object model
status: built
synonyms:
rules: WIN-13
compat: HyperCard, LiveCode
platforms: all
---

# closeBackground

Sent to a card when its background closes: when its stack closes, or before a card with another background opens.

## Syntax

```syntax
on closeBackground [<backgroundID>]
  <statements>
end closeBackground
```

## Description

Only cards with a background get it, once for each one that changes (OBJ-33). The parameter is the background's id. It comes after `closeCard`.

## Examples

```xtalk
create stack "Other"
create background "Frame"
set the script of background 1 of stack "Other" to "on closeBackground; put bye; end closeBackground"
close stack "Other"
```

```output
bye
```

## Related

[`openBackground`](openBackground.message.md), [`closeCard`](closeCard.message.md), [`closeStack`](closeStack.message.md)
