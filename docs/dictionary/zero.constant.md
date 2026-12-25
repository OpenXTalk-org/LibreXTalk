---
name: zero
type: constant
layer: core syntax
status: built
synonyms: one, two, three, four, five, six, seven, eight, nine, ten
rules: CST-2
compat: HyperCard, LiveCode, OpenXTalk
platforms: all
---

# zero

The numbers 0 to 10 as words.

## Syntax

```syntax
zero | one | two | three | four | five | six | seven | eight | nine | ten
```

## Description

A variable of the same name wins over the constant where it has a value.

## Examples

```xtalk
put three * four
put ten + one
```

```output
12
11
```

## Related

[`pi`](pi.constant.md), [`infinity`](infinity.constant.md)
