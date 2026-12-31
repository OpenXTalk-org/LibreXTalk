---
name: copy
type: command
layer: object model
status: built
synonyms:
rules: CPY-2, CPY-3, CPY-7, CPY-10, CPY-11, CPY-12, CPY-13
compat: LiveCode
platforms: all
---

# copy

Copies an object to the clipboard, or to another place.

## Syntax

```syntax
copy
copy <object> [and <object> ...]
copy <control> to <card, group, or stack>
copy <card> to <stack>
copy <chunk> of <container>
```

## Description

`copy line 2 of field "F"`: a chunk's text goes on the clipboard, as `set the clipboardData["text"]` puts it there (CPY-12).

Without an object, it copies what is selected. With a place, the clipboard stays as it was, and `it` is the new object. A control copied to a stack goes on the card the stack shows (CPY-13). A card copied to another stack takes its backgrounds along. With no object selected, the text selected in a field is copied (CPY-7).

In the Mac app, copied objects can also be pasted in OpenXTalk or LiveCode 9 (CPY-11), and in another copy of libreXTalk, with their scripts, custom properties, styled text, and pictures. Icons, and graphics drawn by a path, become its SVG icon widgets, which have one color and no line. Browser parts, clips, and kinds written in a script that extend none of OpenXTalk's aren't given to it. A script using words only libreXTalk has won't run there.

Graphics and icons, and the images among them, are also put on the system's clipboard as an SVG picture, as a picture and as text, for drawing programs such as Adobe Illustrator to paste (CPY-10). Shapes stay shapes, grouped as they are here; buttons and fields are left out. A web page can give it as text only, in browsers that don't take SVG.

## Examples

```xtalk
create button "A"
create card "Two"
copy button "A" of card 1 to card "Two"
put the number of buttons of card "Two"
```

```output
1
```

## Related

[`cut`](cut.command.md), [`paste`](paste.command.md), [`clone`](clone.command.md)
