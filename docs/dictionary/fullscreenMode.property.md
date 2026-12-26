---
name: fullscreenMode
type: property
layer: object model, backend
status: built
synonyms:
rules: WIN-51
compat: LiveCode, OpenXTalk
platforms: all
---

# fullscreenMode

How a stack fills the screen while its `fullscreen` is true. It is empty by default.

## Syntax

```syntax
set the fullscreenMode of <stack> to {empty | "exactFit" | "letterbox" | "noBorder" | "noScale" | "showAll"}
the fullscreenMode of <stack>
```

## Description

- empty: the stack becomes the size of the screen, at its normal scale, and gets `resizeStack`.
- `exactFit`: the card is stretched to the screen, which can change its proportions.
- `letterbox`: the card is as large as fits, in its own proportions, with black beside it or above and below.
- `noBorder`: the card fills the screen in its own proportions, and what doesn't fit is cut off.
- `noScale`: the card keeps its size, in the middle of the screen.
- `showAll`: as `letterbox`, but controls outside the card show in the space around it.

All but the empty one leave the stack's `rect` as it is, so scripts see the same places and sizes. It has no effect while the stack isn't fullscreen. It is read back in lowercase, except `showAll`, as in OpenXTalk. Any other value is an error.

## Examples

```xtalk
set the fullscreenMode of this stack to "letterbox"
set the fullscreen of this stack to true
put the fullscreenMode of this stack
```

```output
letterbox
```

## Related

[`fullscreen`](fullscreen.property.md), [`scaleFactor`](scaleFactor.property.md), [`resizeStack`](resizeStack.message.md)
