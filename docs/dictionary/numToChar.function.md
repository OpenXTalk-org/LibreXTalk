---
name: numToChar
type: function
layer: engine
status: built
synonyms: numToCodepoint
rules: VAL-17
compat: HyperCard, LiveCode
platforms: all
---

# numToChar

The character with a Unicode code point.

## Syntax

```syntax
numToChar(<number>)
numToCodepoint(<number>)
```

## Description

Characters are Unicode, so any code point works, and `numToCodepoint`, LiveCode 7's name, is the same function (VAL-17).

## Examples

```xtalk
put numToChar(65)
```

```output
A
```

## Related

[`charToNum`](charToNum.function.md)
