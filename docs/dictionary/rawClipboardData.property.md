---
name: rawClipboardData
type: property
layer: engine, host
status: built
synonyms:
rules: CPY-6
compat: LiveCode
platforms: all
---

# rawClipboardData

What is on the system's clipboard, by the system's own names for each kind, as binary data.

## Syntax

```syntax
the rawClipboardData
the rawClipboardData[<system's name>]
set the rawClipboardData[<system's name>] to <data>
set the rawClipboardData to empty
```

## Description

It is used between `lock the clipboard` and `unlock the clipboard`; otherwise it is an error (CPY-6). The names are macOS's in the Mac app (`public.utf8-plain-text`, `public.html`) and MIME types elsewhere (`text/plain`). Empty it before setting a kind, unless a script set what is there. Text is encoded: use `textEncode` and `textDecode`.

## Examples

```xtalk
lock the clipboard
set the rawClipboardData to empty
set the rawClipboardData["public.utf8-plain-text"] to textEncode("hello", "UTF-8")
unlock the clipboard
put the clipboardData["text"]
```

```output
hello
```

## Related

[`clipboardData`](clipboardData.property.md), [`fullClipboardData`](fullClipboardData.property.md), [`lock clipboard`](lock-clipboard.command.md)
