---
name: clipboardData
type: property
layer: engine, host
status: partial
synonyms:
rules: CPY-4
compat: LiveCode
platforms: all
---

# clipboardData

The clipboard's contents by kind, as an array: `text` so far.

## Syntax

```syntax
the clipboardData
the clipboardData[<kind>]
set the clipboardData[<kind>] to <value>
set the clipboardData to <array or text>
```

## Description

`the clipboardData["text"]` is the text on the clipboard, empty when there is none; setting it puts text on the clipboard, as `put ... into the clipboard` does (CPY-4). Setting the whole `clipboardData` to text sets its `text`; to an array, every kind it has. Other kinds (`html`, `rtf`, `image`) are kept as given but not yet shared with the system's clipboard.

The clipboard holds one thing: setting it replaces copied objects, and `copy` replaces it. The engine keeps its own clipboard; a web page also puts the text on the system's clipboard where the browser allows it. Reading the system's clipboard is not built yet.

## Examples

```xtalk
set the clipboardData["text"] to "abc"
put the clipboardData["text"]
put the keys of the clipboardData
```

```output
abc
text
```

## Related

[`clipboard`](clipboard.function.md), [`copy`](copy.command.md), [`paste`](paste.command.md)
