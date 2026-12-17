---
name: iconFamilies
type: function
layer: standard library
category: ide
status: built
synonyms: iconNamesForFamily, setCurrentIconFamily, xtIconPath, xtIconFolder
rules: SVI-1, SVI-4
compat: OXT (the maintainer's libSVGIcons library)
platforms: all
---

# iconFamilies

The SVG icon families loaded, one per line, in alphabetical order. `iconNamesForFamily(family)` gives a family's icon names; `setCurrentIconFamily(family)` makes it the one a name without a family is looked for in, and gives empty, or why not. An svgIcon's `iconPresetName` draws `"Family/name"`, or a name of the current family. `xtIconPath(name)` gives the path itself, and `xtIconFolder()` the folder the bundled families are read from (`icons/` beside the IDE's stacks), which a script may override.

## Syntax

```syntax
iconFamilies()
iconNamesForFamily(<family>)
setCurrentIconFamily(<family>)
xtIconPath(<family/name> | <name>)
```

## Examples

```xtalk
put "M0 0L10 10" into tIcons["up"]
put "M10 10L0 0" into tIcons["down"]
addIconFamily "Arrows", tIcons
put iconFamilies() & ":" && iconNamesForFamily("Arrows") && xtIconPath("Arrows/up")
```

```output
Arrows: down
up M0 0L10 10
```

## Related

[`loadIconSetFromTSVFile`](loadIconSetFromTSVFile.command.md), `iconPresetName` (of an svgIcon)
