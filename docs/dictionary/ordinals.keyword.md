---
name: ordinals
type: keyword
layer: core syntax
status: built
synonyms: first, second, third, fourth, fifth, sixth, seventh, eighth, ninth, tenth, last, mid, middle, any
rules:
compat: HyperCard, LiveCode
platforms: all
---

# ordinals

Words that pick a chunk or object by position: first to tenth, last, mid (middle), and any.

## Syntax

```syntax
first | second | third | fourth | fifth | sixth | seventh | eighth | ninth | tenth <chunk or object>
last | mid | middle | any <chunk or object>
```

## Description

`mid` is piece n div 2 + 1. `any` picks one at random.

## Examples

```xtalk
put first word of "a b c"
put last item of "a,b,c"
put mid char of "abc"
```

```output
a
c
b
```

## Related

[`char`](char.chunk.md)
