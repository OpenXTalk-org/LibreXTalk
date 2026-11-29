---
name: subtract
type: command
layer: core syntax, engine
status: built
synonyms:
rules:
compat: HyperCard, LiveCode
platforms: all
---

# subtract

Subtracts a container's number from a value, in place.

## Syntax

```syntax
subtract <number> from <container>
```

## Description

The container is a variable, field, chunk, or array element holding a number. A container that is not a number is an error.

## Examples

```xtalk
put 10 into x
subtract 4 from x
put x
```

```output
6
```

## Related

[`put`](put.command.md)
