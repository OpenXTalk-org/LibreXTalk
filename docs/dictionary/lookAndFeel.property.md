---
name: lookAndFeel
type: property
layer: engine
status: partial
synonyms: emacsKeyBindings, pointerFocus, raiseMenus, raisePalettes, systemFileSelector, selectionHandleColor, showInvisibles, stackFileVersion, explicitVariables, preserveVariables, explicitVars, preserveVars
rules: SET-5, SYN-5
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# lookAndFeel

Settings MetaCard's and LiveCode's development environments keep in their preferences and set when they start: which platform controls look like, how windows layer, what the editor does.

## Syntax

```syntax
the lookAndFeel
set the lookAndFeel to "Motif"
```

## Description

They belong to no object. A script can set and read them, and an IDE saved for another engine sets them as it did there. libreXTalk remembers them but, apart from the backdrop, doesn't act on them yet: the page's controls follow its themes, not the lookAndFeel.

| setting | default | what it may be |
|---|---|---|
| `lookAndFeel` | Appearance Manager | Appearance Manager, Macintosh, Motif, Windows 95 |
| `emacsKeyBindings` | false | true or false |
| `pointerFocus` | true | true or false |
| `raiseMenus` | true | true or false |
| `raisePalettes` | true | true or false |
| `systemFileSelector` | true | true or false |
| `selectionHandleColor` | 0,0,0 | a color |
| `showInvisibles` | false | true or false |
| `backdrop` | none | none, a color, or a pattern; see [`backdrop`](backdrop.property.md), which is drawn |
| `hideBackdrop` | false | true or false; see [`backdrop`](backdrop.property.md) |
| `stackFileVersion` | 8.1 | 2.4, 2.7, 5.5, 7.0, 8.0, 8.1 |
| `explicitVariables` | false | true or false |
| `preserveVariables` | false | true or false |

The defaults are OpenXTalk's Dictionary's where it gives one, otherwise as observed in OpenXTalk Beyond (2026-12-10). A choice is kept as written above, in any case it was set in. Setting one to something it may not be is an error, and it stays as it was.

`explicitVariables` would make scripts declare their variables; that waits for the decision on strict and lenient modes. `stackFileVersion` doesn't change how libreXTalk saves.

## Examples

```xtalk
set the lookAndFeel to "motif"
put the lookAndFeel
```

```output
Motif
```

## Related

[`brush`](brush.property.md)
