---
name: loadIconSetFromTSVFile
type: command
layer: standard library
category: ide
status: built
synonyms: addIconFamily, loadAllIconSets, loadOXTIcons
rules: SVI-2, SVI-3
compat: OXT (the maintainer's libSVGIcons library)
platforms: all
---

# loadIconSetFromTSVFile

Loads an SVG icon family from a file of lines `name<tab>SVG path`, as the maintainer's libSVGIcons library reads them; a header line `Name<tab>SVGPath` is skipped, and so are lines that start with `#` (an icon set's notes and license), and the result says how many other lines weren't icons. `addIconFamily family, array` adds one, as in OXT's SVG icon library: an array of names to arrays with `svg` and `codepoint`, or of names to SVG paths. `loadOXTIcons` loads the OpenXTalk set as `OXTide`, and `loadAllIconSets` that and the bundled IonIcons (MIT), MaterialIcons4 (Apache-2.0) and BoxIcons (MIT) sets.

## Syntax

```syntax
loadIconSetFromTSVFile <family>, <path>
addIconFamily <family>, <array>
loadAllIconSets
loadOXTIcons
```

## Examples

```xtalk
put "M0 0L10 10" into tIcons["up"]
addIconFamily "Arrows", tIcons
put iconNamesForFamily("Arrows")
```

```output
up
```

## Related

[`iconFamilies`](iconFamilies.function.md), `iconPresetName` (of an svgIcon)
