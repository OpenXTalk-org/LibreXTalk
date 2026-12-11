---
name: baseConvert
type: function
layer: engine
status: built
synonyms:
rules: VAL-18
compat: LiveCode
platforms: all
---

# baseConvert

A whole number written in one base, written in another.

## Syntax

```syntax
baseConvert(<number>, <from base>, <to base>)
```

## Description

The bases are from 2 to 36; digits past 9 are letters, and the answer uses capitals (VAL-18). Hexadecimal text without `0x`, such as `3E`, isn't a number by itself (`"3E" is a number` is false), so `baseConvert("3E", 16, 10)` is how to read it; `0x3E` is read as hexadecimal anywhere a number is. A number that doesn't fit its base, or a base outside 2 to 36, is an error. Checked against OpenXTalk 9.7.1, 2026-12-11.

## Examples

```xtalk
put baseConvert("3E", 16, 10)
put baseConvert(255, 10, 16)
put baseConvert(5, 10, 2)
put 0x3E + 0
```

```output
62
FF
101
62
```

## Related

[`numToChar`](numToChar.function.md), [`is a`](is-a.operator.md)
