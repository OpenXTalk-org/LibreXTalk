---
name: heapSpace
type: function
layer: engine
status: built
synonyms:
rules: MHC-31
compat: HyperCard
platforms: all
---

# heapSpace

HyperCard's free memory, kept so that its stacks run.

## Syntax

```syntax
the heapSpace
heapSpace()
```

## Description

HyperCard stacks look at it before they show a large picture or play a sound. libreXTalk has no fixed amount of memory to run out of, so it is always 2147483647, the largest number HyperCard could have given: there is enough.

## Examples

```xtalk
put the heapSpace > 200000
```

```output
true
```

## Related

[`diskSpace`](diskSpace.function.md)
