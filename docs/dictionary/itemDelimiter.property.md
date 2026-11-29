---
name: itemDelimiter
type: property
layer: engine
status: built
synonyms:
rules:
compat: HyperCard, LiveCode
platforms: all
---

# itemDelimiter

The text that separates items. Comma by default; it may be several characters but not empty.

## Syntax

```syntax
the itemDelimiter
set the itemDelimiter to <text>
```

## Examples

```xtalk
set the itemDelimiter to "|"
put item 2 of "a|b|c"
```

```output
b
```

## Related

[`item`](item.chunk.md)
