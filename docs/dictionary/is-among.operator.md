---
name: is among
type: operator
layer: core syntax, engine
status: built
synonyms: is not among
rules: OPR-3, OPR-6
compat: LiveCode
platforms: all
---

# is among

True when a value is one of the items, words, lines, or characters of other text, compared as `=` compares text (ignoring case unless `the caseSensitive` is true). `is among the keys of` an array is true when the value is one of its keys (OPR-6).

## Syntax

```syntax
<value> is [not] among the items | words | lines | chars of <text>
<value> is [not] among the keys of <array>
```

## Examples

```xtalk
put "b" is among the items of "a,b,c"
put "z" is not among the words of "x y"
```

```output
true
true
```
