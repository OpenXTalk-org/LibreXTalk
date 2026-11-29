---
name: fontNames
type: function
layer: standard library
status: built
synonyms:
rules: FNT-1
compat: LiveCode
platforms: all
---

# fontNames

The fonts a script can choose from, one per line.

## Syntax

```syntax
the fontNames
fontNames()
```

## Description

The host may list the system's own fonts. Where it doesn't, the list is a set that every browser and desktop understands: the generic CSS families `sans-serif`, `serif`, and `monospace`, then common fonts such as Helvetica, Times, and Courier (FNT-1, Provisional).

## Examples

```xtalk
put line 1 of the fontNames
```

```output
sans-serif
```
