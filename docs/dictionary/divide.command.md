---
name: divide
type: command
layer: core syntax, engine
status: built
synonyms:
rules:
compat: HyperCard, LiveCode
platforms: all
---

# divide

Divides a container's number by a value, in place.

## Syntax

```syntax
divide <container> by <number>
```

## Description

The container is a variable, field, chunk, or array element holding a number. A container that is not a number is an error.

## Examples

```xtalk
put 10 into x
divide x by 4
put x
```

```output
2.5
```

## Related

[`put`](put.command.md)
