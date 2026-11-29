---
name: global
type: command
layer: core syntax, engine
status: built
synonyms:
rules:
compat: HyperCard, LiveCode
platforms: all
---

# global

Declares global variables: shared by every handler that declares them, and kept between runs.

## Syntax

```syntax
global <name> [, <name> ...]
```

## Description

Each handler that uses a global must declare it.

## Examples

```xtalk
global gCount
put 1 into gCount
on bump
  global gCount
  add 1 to gCount
end bump
bump
put gCount
```

```output
2
```

## Related

[`local`](local.command.md)
