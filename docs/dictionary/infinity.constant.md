---
name: infinity
type: constant
layer: core syntax
status: built
synonyms:
rules: CST-2
compat: LiveCode, OpenXTalk
platforms: all
---

# infinity

A number larger than any other.

## Syntax

```syntax
infinity
```

## Description

It shows as `inf`. A variable of the same name wins over the constant where it has a value.

## Examples

```xtalk
put infinity > 10 ^ 300
```

```output
true
```
