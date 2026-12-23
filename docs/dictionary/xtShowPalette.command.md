---
name: xtShowPalette
type: command
layer: standard library
category: ide
status: built
synonyms: xtPaletteNames, xtShowAbout, xtShowBrushSettings
rules: IDE-20, IDE-21, TL-24
compat:
platforms: all
---

# xtShowPalette

Shows one of the IDE's palettes from its `ide` folder: Align & Distribute, the Text palette, the Window Manager, or Brush Settings.

## Syntax

```syntax
xtShowPalette <file name>, <stack name>
xtPaletteNames()
xtShowAbout
xtShowBrushSettings
```

## Description

The IDE's palettes are stack files in the `ide` folder beside the IDE's page (IDE-20), each named in the folder's `index.txt`. `xtShowPalette` opens `ide/<file name>.xtstack.html` the first time, then shows the named stack as a palette and keeps its title bar on the screen ([`xtKeepOnScreen`](xtKeepOnScreen.command.md)). Closing a palette keeps its stack, so the file is read once. A file that isn't there does nothing.

The Tools menu's Align & Distribute, Text Palette, and Window Manager items call it. `xtPaletteNames()` gives the palettes' stack names, one a line; the Windows menu lists them with the IDE's own windows ([`xtIdeStack`](xtIdeStack.function.md)).

`xtShowBrushSettings` shows Brush Settings (TL-24): the brush's shape, and sliders for [`brushHardness`, `brushSpacing`, and `brushOpacity`](brush.property.md) with a preview of a stroke. Tools > Brush Settings..., a double-click on BRUSH # in the Tools palette, and the Tour's Painting card call it.

`xtShowAbout` shows the About box from the same folder, as a window of its own: the version (`the version`), the license, the logo, and libreXTalk's mascot, an axolotl. Help > About libreXTalk calls it.

## Examples

```xtalk
put "Window Manager" is among the lines of xtPaletteNames()
put "Brush Settings" is among the lines of xtPaletteNames()
```

```output
true
true
```

## Related

[`xtKeepOnScreen`](xtKeepOnScreen.command.md), [`xtIdeStack`](xtIdeStack.function.md), [`brush`](brush.property.md)
