---
name: JPEGQuality
type: property
layer: engine
status: built
synonyms:
rules: IMG-5
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# JPEGQuality

How much of a picture the JPEG files made by `export` keep.

## Syntax

```syntax
set the JPEGQuality to <number>
```

## Description

From 1, the smallest files, to 100, the best pictures; 100 at first. It counts for every JPEG made after it is set.

## Examples

```xtalk
set the JPEGQuality to 80
put the JPEGQuality
```

```output
80
```

## Related

[`export`](export.command.md)
