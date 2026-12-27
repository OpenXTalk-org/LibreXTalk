---
name: fullDragData
type: property
layer: engine, backend
status: built
synonyms:
rules: DRG-7
compat: LiveCode, OpenXTalk
platforms: all
---

# fullDragData

What a drag carries, as an array by type.

## Syntax

```syntax
the fullDragData
the fullDragData[<type>]
set the fullDragData[<type>] to <data>
set the fullDragData to empty
```

## Description

In libreXTalk it is the same as [`dragData`](dragData.property.md), which can hold any type. Setting it to empty clears what is there, so do that first in `dragStart`. Not yet: making one form of text from another, as `rtf` from `html`.

## Examples

```xtalk
set the fullDragData to empty
set the fullDragData["text"] to "hello"
put the dragData["text"]
```

```output
hello
```

## Related

[`dragData`](dragData.property.md), [`rawDragData`](rawDragData.property.md)
