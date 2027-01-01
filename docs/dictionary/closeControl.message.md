---
name: closeControl
type: message
layer: object model
status: built
synonyms: 
rules: EVT-29
compat: LiveCode, OpenXTalk
platforms: all
---

# closeControl

Sent to each group of a card when the card closes.

## Syntax

```syntax
on closeControl
  <statements>
end closeControl
```

## Description

Groups hear it from the front one back, a group before those in it. A group that is a background hears it only when the card gone to doesn't have it.

## Examples

```xtalk
create group "G"
set the script of group "G" to "on closeControl; put the short name of me; end closeControl"
create card "Two"
go card 1
go card 2
```

```output
G
```

## Related

[`openControl`](openControl.message.md), [`closeCard`](closeCard.message.md)
