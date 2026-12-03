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

The generic names `sans-serif`, `serif`, and `monospace` come first: every system has a font for each. Then come the fonts installed on this computer (FNT-1):

- `xt` and native apps list them all.
- A web page finds the common macOS, Windows, and Linux fonts that are there. In Chrome and Edge it can list them all once the person allows it (**Use my fonts** on the test page).
- Where the host can't tell, common fonts such as Helvetica, Times, and Courier are listed.

A `textFont` that isn't installed shows as another font of its kind (a monospaced one for Courier, a serif one for Times), so a stack from another system still looks about right (FNT-2).

## Examples

```xtalk
put line 1 of the fontNames
```

```output
sans-serif
```
