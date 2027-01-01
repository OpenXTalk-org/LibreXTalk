---
name: fileType
type: property
layer: engine, backend
status: partial
synonyms: 
rules: SET-8
compat: LiveCode, OpenXTalk
platforms: all
---

# fileType

The creator and type a new file gets on an old Mac.

## Syntax

```syntax
the fileType
set the fileType to <eight characters>
```

## Description

Kept for scripts that set it, with no effect: macOS no longer uses them. Empty at first.

## Examples

```xtalk
set the fileType to "ttxtTEXT"
put the fileType
```

```output
ttxtTEXT
```

## Related

[`put`](put.command.md)
