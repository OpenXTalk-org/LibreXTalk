---
name: startValue
type: property
layer: object model
status: built
synonyms:
rules: SCB-6
compat: HyperCard, LiveCode
platforms: all
---

# startValue

The value at the scrollbar's start: its left end, or its top when it is vertical. It may be above the [endValue](endValue.property.md), and the scrollbar then counts down (SCB-6). Applies to: scrollbars.

## Syntax

```syntax
the startValue of <object>
set the startValue of <object> to <value>
```

## Examples

```xtalk
create scrollbar "S"
put the startValue of scrollbar "S"
```

```output
0
```
