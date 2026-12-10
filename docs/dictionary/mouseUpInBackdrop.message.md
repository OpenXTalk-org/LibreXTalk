---
name: mouseUpInBackdrop
type: message
layer: backend
status: built
synonyms: mouseDownInBackdrop
rules: BDR-1
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# mouseUpInBackdrop

Sent to the current card when the mouse is pressed on the [`backdrop`](backdrop.property.md) (`mouseDownInBackdrop`) and let go there (`mouseUpInBackdrop`), with the mouse button as its parameter.

## Syntax

```syntax
on mouseUpInBackdrop pButton
```

## Description

Only while there is a backdrop. A kiosk can use it to bring its own window back to the front, or to ignore clicks outside its windows.

## Examples

```xtalk
on mouseUpInBackdrop pButton
  go to card 1
end mouseUpInBackdrop
```

## Related

[`backdrop`](backdrop.property.md), [`mouseUp`](mouseUp.message.md)
