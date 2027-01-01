---
name: openControl
type: message
layer: object model
status: built
synonyms: 
rules: EVT-29
compat: LiveCode, OpenXTalk
platforms: all
---

# openControl

Sent to each group of a card when the card has opened.

## Syntax

```syntax
on openControl
  <statements>
end openControl
```

## Description

Groups hear it from the front one back, a group before those in it. A group that is a background hears it only when the card left didn't have it.

## Examples

```xtalk
create card "Two"
go card 2
create group "G"
go card 1
set the script of group "G" of card 2 to "on openControl; put the short name of me; end openControl"
go card 2
```

```output
G
```

## Related

[`preOpenControl`](preOpenControl.message.md), [`closeControl`](closeControl.message.md), [`openCard`](openCard.message.md)
