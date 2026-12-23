---
name: itemDelimiter
type: property
layer: engine
status: built
synonyms: itemDel
rules: DLM-3, PRP-9
compat: HyperCard, LiveCode, OpenXTalk
platforms: all
---

# itemDelimiter

The text that separates items. Comma by default; it may be several characters but not empty. `itemDel` is its short form.

## Description

It belongs to the handler that sets it, as in OpenXTalk (DLM-3): each handler starts with a comma, a handler it calls starts with a comma too, and when the handler ends, the setting is gone. Code run by `do` shares the setting of the handler that runs it. [`the lineDelimiter`](lineDelimiter.property.md), [`the columnDelimiter`](columnDelimiter.property.md) and [`the rowDelimiter`](rowDelimiter.property.md) work the same way.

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
