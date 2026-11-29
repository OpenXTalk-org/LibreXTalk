---
name: multiply
type: command
layer: core syntax, engine
status: built
synonyms:
rules:
compat: HyperCard, LiveCode
platforms: all
---

# multiply

Multiplys a container's number by a value, in place.

## Syntax

```syntax
multiply <container> by <number>
```

## Description

The container is a variable, field, chunk, or array element holding a number. A container that is not a number is an error.

## Examples

```xtalk
put 10 into x
multiply x by 3
put x
```

```output
30
```

## Related

[`put`](put.command.md)
