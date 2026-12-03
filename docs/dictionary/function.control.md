---
name: function
type: control
layer: core syntax
status: built
synonyms:
rules: LIB-3, HND-19, HND-20
compat: HyperCard, LiveCode
platforms: all
---

# function

Defines a function handler, which returns a value.

## Syntax

```syntax
[private] function <name> [<param> [, <param> ...]]
  <statements>
  return <value>
end <name>
```

## Description

`private function` is read as in LiveCode, but not enforced yet (HND-19, see [`on`](on.control.md)).

Two handlers with the same name in one script give a warning, and the last one is used (HND-20, see [`on`](on.control.md)).

Call it as `name(args)`. A function with no parameters can also be read as `the name`.

## Examples

```xtalk
function double n
  return n * 2
end double
put double(21)
function answerToAll
  return 42
end answerToAll
put the answerToAll
```

```output
42
42
```

## Related

[`on`](on.control.md), [`return`](return.command.md)
