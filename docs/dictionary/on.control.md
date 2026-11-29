---
name: on
type: control
layer: core syntax
status: built
synonyms: command
rules:
compat: HyperCard, LiveCode
platforms: all
---

# on

Defines a command handler: what happens when a message of that name arrives.

## Syntax

```syntax
on <name> [<param> [, <param> ...]]
  <statements>
end <name>
```

## Description

`command` is a synonym for `on`, as in LiveCode and OpenXTalk: `command greet pName ... end greet` (HND-13).

Parameters may be separated by commas, spaces, or both. Missing arguments are empty; extra ones are ignored. `return` in a command handler sets `the result`.

## Examples

```xtalk
on greet who
  put "hello" && who
end greet
greet "Ada"
```

```output
hello Ada
```

## Related

[`function`](function.control.md), [`pass`](pass.command.md), [`return`](return.command.md)
