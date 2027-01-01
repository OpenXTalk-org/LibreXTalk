---
name: fontFilesInUse
type: property
layer: engine
status: built
synonyms:
rules: FNT-8
compat: LiveCode
platforms: all
---

# fontFilesInUse

The paths of the font files in use, one per line, in the order they were loaded. Read-only.

## Syntax

```syntax
the fontFilesInUse
```

## Description

[`start using font file`](start-using-font-file.command.md) adds to them, and `stop using font file` takes away.

## Examples

```xtalk
put the number of lines of the fontFilesInUse
```

```output
0
```
