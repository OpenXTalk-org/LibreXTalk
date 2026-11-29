---
name: length
type: function
layer: engine
status: built
synonyms: len
rules:
compat: HyperCard, LiveCode
platforms: all
---

# length

The number of characters in text.

## Syntax

```syntax
length(<text>)
the length of <text>
```

## Description

Characters are Unicode code points.

## Examples

```xtalk
put length("hello")
put the length of "héllo"
```

```output
5
5
```
