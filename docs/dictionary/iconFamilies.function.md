---
name: iconFamilies
type: function
layer: standard library
category: ide
status: built
synonyms: iconNames, iconNamesForFamily, getCurrentIconFamily, setCurrentIconFamily, iconSVGPathFromName, iconCodepointFromName, xtIconField, xtIconFolder
rules: SVI-1, SVI-4, SVI-5
compat: OXT, LiveCode (their SVG icon library)
platforms: all
---

# iconFamilies

The SVG icon families loaded, one per line, in the order they were added; the API is that of OXT's and LiveCode's SVG icon library, as OXT-Beyond answers it. `iconNamesForFamily(family)` gives a family's icon names in alphabetical order, `iconNames()` the current family's. `getCurrentIconFamily()` and `setCurrentIconFamily(family)` get and set the family a name without one is looked for in first (an unknown family is an error). `iconSVGPathFromName(name)` and `iconCodepointFromName(name)` give an icon's SVG path and codepoint for `"Family/name"`, or for a name in the current family and then the others; empty for a name not loaded. An svgIcon's `iconPresetName` finds its path the same way. The family OXTide, OpenXTalk's own icons, is there and current from the start; its file is read when icons are first asked for (SVI-5). The `xt` program has no icon files, so no family until a script adds one. `xtIconFolder()` is the folder the bundled families are read from (`icons/` beside the IDE's stacks), which a script may override.

## Syntax

```syntax
iconFamilies()
iconNames()
iconNamesForFamily(<family>)
getCurrentIconFamily()
setCurrentIconFamily(<family>)
iconSVGPathFromName(<family/name> | <name>)
iconCodepointFromName(<family/name> | <name>)
```

## Examples

```xtalk
put "M0 0L10 10" into tIcons["up"]
put "M10 10L0 0" into tIcons["down"]
addIconFamily "Arrows", tIcons
put iconFamilies() & ":" && iconNamesForFamily("Arrows") && iconSVGPathFromName("up")
```

```output
Arrows: down
up M0 0L10 10
```

## Related

[`loadIconSetFromTSVFile`](loadIconSetFromTSVFile.command.md), `iconPresetName` (of an svgIcon)
