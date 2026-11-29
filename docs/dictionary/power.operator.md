---
name: ^
type: operator
layer: core syntax, engine
status: built
synonyms:
rules: OPR-1
compat: HyperCard, LiveCode
platforms: all
---

# ^

Raises a number to a power.

## Syntax

```syntax
<number> ^ <number>
```

## Description

`^` binds tighter than `*` and `/`, and looser than unary minus and `not`, as in HyperTalk, so `-2 ^ 2` is 4. A chain runs left to right like every xTalk operator: `2 ^ 3 ^ 2` is 64. A power with no real answer, such as `-8 ^ 0.5`, is an error.

## Examples

```xtalk
put 2 ^ 10
put 2 * 3 ^ 2
put 9 ^ 0.5
```

```output
1024
18
3
```

## Related

[`*`](times.operator.md), [`sqrt`](sqrt.function.md)
