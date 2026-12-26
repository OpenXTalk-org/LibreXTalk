---
name: thumbPosition
type: property
layer: object model
status: built
synonyms: thumbPos
rules: SYN-4, SCB-4
compat: HyperCard, LiveCode
platforms: all
---

# thumbPosition

Where the scrollbar's thumb is, between the start and end values. Applies to: scrollbars.


`thumbPos` is its short form, as in OpenXTalk (SYN-4).

It stays between the `startValue` and the `endValue`, and, once a scrollbar has a [`thumbSize`](thumbSize.property.md), leaves room for the thumb at the end (SCB-4).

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
