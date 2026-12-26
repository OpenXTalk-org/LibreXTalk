---
name: fullscreen
type: property
layer: object model, backend
status: built
synonyms:
rules: WIN-50, WIN-52
compat: LiveCode, OpenXTalk
platforms: all
---

# fullscreen

Whether a stack covers the whole screen, without a title bar or edges. It is false by default.

## Syntax

```syntax
set the fullscreen of <stack> to {true | false}
the fullscreen of <stack>
```

## Description

Setting it back to false puts the stack's window where it was, at the size it had. While it is true, setting the stack's size or place does nothing. `the decorations` stay as they were, though none are shown. How the stack fills the screen is its [`fullscreenMode`](fullscreenMode.property.md): by default it becomes the screen's size and gets `resizeStack`.

Escape leaves fullscreen when no script handles the key. To keep a stack fullscreen, as for a kiosk, handle `escapeKey` and don't pass it. (This is libreXTalk's own.)

In a web page, the screen is the page. A stack saved while it is fullscreen opens again in a window.

## Examples

```xtalk
set the rect of this stack to "100,100,500,400"
set the fullscreen of this stack to true
put the fullscreen of this stack
set the fullscreen of this stack to false
put the rect of this stack
```

```output
true
100,100,500,400
```

## Related

[`fullscreenMode`](fullscreenMode.property.md), [`scaleFactor`](scaleFactor.property.md), [`resizeStack`](resizeStack.message.md), [`decorations`](decorations.property.md)
