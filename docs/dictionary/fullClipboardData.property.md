---
name: fullClipboardData
type: property
layer: engine, host
status: built
synonyms:
rules: CPY-6, CPY-10
compat: LiveCode
platforms: all
---

# fullClipboardData

The clipboard's contents by kind, with each kind of picture apart.

## Syntax

```syntax
the fullClipboardData[<kind>]
set the fullClipboardData[<kind>] to <value>
set the fullClipboardData to empty
```

## Description

The kinds of `the clipboardData`, and `png`, `jpeg`, `gif`, and `svg` (a picture from a drawing program, as its SVG text; CPY-10). Setting one leaves the other kinds there, where setting one of `the clipboardData` replaces them all (CPY-6); so a script can give the same thing as text and as HTML.

## Examples

```xtalk
set the fullClipboardData to empty
set the fullClipboardData["text"] to "hi"
set the fullClipboardData["html"] to "<b>hi</b>"
put the clipboardData["text"] && the clipboardData["html"]
```

```output
hi <b>hi</b>
```

## Related

[`clipboardData`](clipboardData.property.md), [`rawClipboardData`](rawClipboardData.property.md)
