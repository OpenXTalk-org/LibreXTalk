---
name: preOpenControl
type: message
layer: object model
status: built
synonyms: 
rules: EVT-29
compat: LiveCode, OpenXTalk
platforms: all
---

# preOpenControl

Sent to each group of a card before the card opens.

## Syntax

```syntax
on preOpenControl
  <statements>
end preOpenControl
```

## Description

It comes before `preOpenCard` is over and anything is drawn: the place to make a group ready. Groups hear it from the front one back, a group before those in it. A group that is a background hears it only when the card left didn't have it.

## Examples

```xtalk
create card "Two"
go card 2
create group "G"
go card 1
set the script of group "G" of card 2 to "on preOpenControl; put the short name of me; end preOpenControl"
go card 2
```

```output
G
```

## Related

[`openControl`](openControl.message.md), [`closeControl`](closeControl.message.md), [`preOpenCard`](preOpenCard.message.md)
