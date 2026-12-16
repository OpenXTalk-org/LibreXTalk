---
name: xtUseScriptColors
type: command
layer: standard library
category: ide
status: built
synonyms: xtScriptColorSets, xtScriptColorSet, xtScriptColorsFolder, xtReadScriptColors, xtListScriptColors, xtPickScriptColors, xtAddScriptColors
rules: IDE-8
compat:
platforms: all
---

# xtUseScriptColors

Uses one of the IDE's script color sets by its name, now and in later sessions.

## Syntax

```syntax
xtUseScriptColors <set name>
xtScriptColorSets()
xtAddScriptColors <file path>
```

## Description

`xtScriptColorSets()` lists the sets: the IDE's own (`Standard`, `High Contrast`, and `Plain`, which colors only comments), then the ones you added, after a `-`. `xtAddScriptColors` adds a set from a text file and uses it; [`xtScriptColors`](xtScriptColors.property.md) says how to write one. Added sets are text files in the folder `Script Colors` of the IDE's support folder ([`xtFolder`](xtFolder.function.md)), so you can also put them there yourself.

The Script Editor's Colors menu does all this; the other handlers are its parts.

## Examples

```xtalk
xtUseScriptColors "High Contrast"
put line 1 of the xtScriptColors
```

```output
name, High Contrast
```

## Related

[`xtScriptColors`](xtScriptColors.property.md)
