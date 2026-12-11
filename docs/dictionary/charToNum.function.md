---
name: charToNum
type: function
layer: engine
status: built
synonyms: codepointToNum
rules: VAL-17
compat: HyperCard, LiveCode
platforms: all
---

# charToNum

The Unicode code point of a character.

## Syntax

```syntax
charToNum(<char>)
codepointToNum(<char>)
```

## Description

`codepointToNum`, LiveCode 7's name, is the same function (VAL-17).

## Examples

```xtalk
put charToNum("A")
```

```output
65
```

## Related

[`numToChar`](numToChar.function.md), [`baseConvert`](baseConvert.function.md)
