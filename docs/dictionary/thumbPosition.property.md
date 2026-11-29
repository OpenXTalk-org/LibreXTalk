---
name: thumbPosition
type: property
layer: object model
status: built
synonyms:
rules:
compat: HyperCard, LiveCode
platforms: all
---

# thumbPosition

Where the scrollbar's thumb is, between the start and end values. Applies to: scrollbars.

## Syntax

```syntax
the thumbPosition of <object>
set the thumbPosition of <object> to <value>
```

## Examples

```xtalk
create scrollbar "S"
set the thumbPosition of scrollbar "S" to 40
put the thumbPosition of scrollbar "S"
```

```output
40
```
