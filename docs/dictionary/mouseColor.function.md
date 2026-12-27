---
name: mouseColor
type: function
layer: engine, backend
status: built
synonyms:
rules: EVT-26
compat: LiveCode, OpenXTalk
platforms: all
---

# mouseColor

The color under the mouse pointer on the current card, as three numbers from 0 to 255: red, green, and blue.

## Syntax

```syntax
the mouseColor
mouseColor()
```

## Description

Empty when the pointer isn't on the card. The page draws a picture of that one pixel each time, so ask once for a click, not all the time. What browser parts and players show isn't in the picture, and neither are other programs. Under the `xt` command line, which draws nothing, it is an error.

## Examples

```xtalk
set the script of this card to "on mouseUp; set the backColor of me to the mouseColor; end mouseUp"
put the script of this card contains "mouseColor"
```

```output
true
```

## Related

[`mouseLoc`](mouseLoc.function.md)
