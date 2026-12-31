---
name: clipboardData
type: property
layer: engine, host
status: partial
synonyms:
rules: CPY-4, CPY-5, CPY-14
compat: LiveCode
platforms: all
---

# clipboardData

The clipboard's contents by kind, as an array.

## Syntax

```syntax
the clipboardData
the clipboardData[<kind>]
set the clipboardData[<kind>] to <value>
set the clipboardData to <array or text>
```

## Description

`the clipboardData["text"]` is the text on the clipboard, empty when there is none; setting it puts text on the clipboard, as `put ... into the clipboard` does (CPY-4). Setting the whole `clipboardData` to text sets its `text`; to an array, every kind it has. The kinds are `text`, `html`, `rtf`, `image`, `files` (paths, one a line), and `private` (CPY-5). `unicode` is the text as UTF-16, for scripts that set or read it that way (CPY-14); it isn't among the keys. One kind isn't made from another yet: text has no `html` unless the program that copied it gave some.

The clipboard holds one thing: setting it replaces copied objects, and `copy` replaces it. It is the system's clipboard, shared with other programs, in the Mac app; on a web page and in the Windows and Linux apps it is the browser's, which holds text, HTML, and PNG pictures, may ask first, and may refuse; the engine then uses its own copy. In `xt` it is always the engine's own.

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

[`rawClipboardData`](rawClipboardData.property.md), [`lock clipboard`](lock-clipboard.command.md), [`clipboard`](clipboard.function.md), [`copy`](copy.command.md), [`paste`](paste.command.md)
