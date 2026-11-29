---
name: add
type: command
layer: core syntax, engine
status: built
synonyms:
rules:
compat: HyperCard, LiveCode
platforms: all
---

# add

Adds a container's number to a value, in place.

## Syntax

```syntax
add <number> to <container>
```

## Description

The container is a variable, field, chunk, or array element holding a number. A container that is not a number is an error.

## Examples

```xtalk
put 10 into x
add 5 to x
put x
```

```output
15
```

## Related

[`put`](put.command.md)
