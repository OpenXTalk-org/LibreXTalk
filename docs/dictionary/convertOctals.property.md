---
name: convertOctals
type: property
layer: engine
status: built
synonyms:
rules: VAL-21
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# convertOctals

Whether text such as `017` counts in eights.

## Syntax

```syntax
the convertOctals
set the convertOctals to {true | false}
```

## Description

False at first: a number that starts with zeros is an ordinary one. When true, a whole number that starts with a zero is read in base 8 by arithmetic, comparisons, and the functions of numbers, such as `max` and `round`. Joining text doesn't change it, and neither do chunk numbers.

It is a setting of the handler: false again in each new one. To change one number's base, use [`baseConvert`](baseConvert.function.md).

## Examples

```xtalk
put "0" & "17" into tMode
put tMode + 0
set the convertOctals to true
put tMode + 0
```

```output
17
15
```

## Related

[`baseConvert`](baseConvert.function.md)
