---
name: xtShowPalette
type: command
layer: standard library
category: ide
status: built
synonyms: xtPaletteNames, xtShowAbout, xtShowBrushSettings, xtTakesParts, xtPlacePart, xtPictureAsIcon, xtOfferFile, xtGradientFrom, xtGradientRuns
rules: IDE-20, IDE-21, IDE-26, IDE-27, IDE-28, IDE-29, IDE-30, SWL-14, TL-24
compat:
platforms: all
---

# xtShowPalette

Shows one of the IDE's palettes from its `ide` folder: Align & Distribute, the Text palette, the Window Manager, Brush Settings, the SVG Icon Browser, the Image Library, or the Unicode Glyph Browser.

## Syntax

```syntax
xtShowPalette <file name>, <stack name>
xtPaletteNames()
xtShowAbout
xtShowBrushSettings
xtTakesParts(<object>)
xtPlacePart <part>, <object dropped on> [, "center"]
xtPictureAsIcon <image>, <button> [, <id wanted>]
xtOfferFile <path>
xtGradientFrom(<gradient line>, <rect>)
xtGradientRuns(<gradient array>, <rect>)
```

## Description

The IDE's palettes are stack files in the `ide` folder beside the IDE's page (IDE-20), each named in the folder's `index.txt`. `xtShowPalette` opens `ide/<file name>.xtstack.html` the first time, then shows the named stack as a palette and keeps its title bar on the screen ([`xtKeepOnScreen`](xtKeepOnScreen.command.md)). Closing a palette keeps its stack, so the file is read once. A file that isn't there does nothing.

The Tools menu's Align & Distribute, Text Palette, SVG Icon Browser, Image Library, Unicode Glyph Browser, and Window Manager items call it. `xtPaletteNames()` gives the palettes' stack names, one a line; the Windows menu lists them with the IDE's own windows ([`xtIdeStack`](xtIdeStack.function.md)).

`xtShowBrushSettings` shows Brush Settings (TL-24): the brush's shape, and sliders for [`brushHardness`, `brushSpacing`, and `brushOpacity`](brush.property.md) with a preview of a stroke. Tools > Brush Settings..., a double-click on BRUSH # in the Tools palette, and the Tour's Painting card call it.

A palette that places parts, as the SVG Icon Browser does, asks `xtTakesParts` whether an object's stack may be given one (IDE-27): only a stack open in a window of its own that can be edited (its [`mode`](mode.property.md) is 1). Palettes, the IDE's own among them, dialogs, and stacks whose `cantModify` is true take none until they are made `topLevel`, and modifiable, again. Scripts may still create objects anywhere.

`xtPlacePart` goes in the palette's `dragEnd`: it copies the part to the card shown where it was dropped, centers it under the pointer, chooses the pointer tool, and selects it. With `"center"` it goes in the middle of the card instead, as for a double-click. The result is the new part's long id, or empty where the stack takes none.

`xtPictureAsIcon` makes an image a button's icon (IDE-30), as the Image Library does when a picture is dropped on a button: a copy is kept in a substack of the button's file named "Resources", made if there is none, and a picture already there is used again. The copy keeps the image's id, or takes the id wanted, if that is above 1000 and free in the file; else it gets one from 200001. The result is the icon's id, or empty where the stack takes no changes.

`xtOfferFile` offers a file a script has just saved as a download, on a web page (STA-29); a native app has written it where the person chose, so there it does nothing. The result is empty, or says why it couldn't.

`xtGradientFrom` turns one of the Color Swatches palette's gradients into an array for an object's [`backGradient`](backGradient.property.md) or [`fillGradient`](fillGradient.property.md) (SWL-14). The line is a name, a type, the stops separated by `;`, and maybe where it runs, separated by `|`; where it runs is the x and y of its from, to, and via points as parts of the rect, from 0 to 1. `xtGradientRuns` gives that last part for a gradient an object has, or empty for the points a new gradient gets.

`xtShowAbout` shows the About box from the same folder, as a window of its own: the version (`the version`), the license, the logo, and libreXTalk's mascot, an axolotl. Help > About libreXTalk calls it.

## Examples

```xtalk
put "Window Manager" is among the lines of xtPaletteNames()
put "Brush Settings" is among the lines of xtPaletteNames()
put xtGradientFrom("Up|linear|0,0,0,0;1,255,255,255|0.5,1,0.5,0,1,1", "10,20,110,60") into tGradient
put tGradient["from"] && tGradient["to"]
```

```output
true
true
60,60 60,20
```

## Related

[`xtKeepOnScreen`](xtKeepOnScreen.command.md), [`xtIdeStack`](xtIdeStack.function.md), [`brush`](brush.property.md)
