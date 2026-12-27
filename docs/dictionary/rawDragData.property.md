---
name: rawDragData
type: property
layer: engine, backend
status: built
synonyms:
rules: DRG-7
compat: LiveCode, OpenXTalk
platforms: all
---

# rawDragData

What a drag carries, by the system's own names for each kind, as binary data.

## Syntax

```syntax
the rawDragData
the rawDragData[<system's name>]
set the rawDragData[<system's name>] to <data>
set the rawDragData to empty
```

## Description

The keys are MIME types, as in a web page (`text/plain`, `text/html`, `image/png`); macOS's names for the same kinds (`public.utf8-plain-text`) find them too. A name that is no known kind is kept as it is. Text is encoded: use `textEncode` and `textDecode`.

## Examples

```xtalk
set the rawDragData["text/plain"] to textEncode("hello", "UTF-8")
put the dragData["text"]
```

```output
hello
```

## Related

[`dragData`](dragData.property.md), [`rawClipboardData`](rawClipboardData.property.md)
