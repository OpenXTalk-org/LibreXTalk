---
name: backdrop
type: property
layer: engine, backend
status: partial
synonyms: hideBackdrop
rules: SET-5, BDR-1, BDR-2
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# backdrop

A borderless layer that stays behind all of the program's windows and hides whatever is behind the program, such as the desktop and other programs' windows: for a presentation or a kiosk.

## Syntax

```syntax
set the backdrop to <color>
set the backdrop to none
the backdrop
set the hideBackdrop to {true | false}
```

## Description

Set it to a color, and the backdrop covers the screen under every window; set it to `none`, and it goes away. In the page it covers the page's screen. A click on it sends `mouseDownInBackdrop` and `mouseUpInBackdrop` to the current card, with the mouse button.

With `the hideBackdrop` true, the backdrop is hidden while another program is in front, and back when this one is; in the page, while the browser's window has no focus. It is false by default, so the backdrop stays.

It may also be a pattern's number or an image's id, as in MetaCard and LiveCode; patterns aren't drawn yet, so the backdrop is then black. The default is `none`.

## Examples

```xtalk
set the backdrop to "black"
put the backdrop
set the backdrop to none
```

```output
black
```

## Related

[`mouseUpInBackdrop`](mouseUpInBackdrop.message.md), [`lookAndFeel`](lookAndFeel.property.md)
