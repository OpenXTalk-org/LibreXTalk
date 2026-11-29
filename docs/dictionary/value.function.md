---
name: value
type: function
layer: engine
status: built
synonyms:
rules: DO-2
compat: HyperCard, LiveCode
platforms: all
---

# value

Evaluates xTalk text as an expression, with the current handler's variables.

## Syntax

```syntax
value(<expression text>)
```

## Description

The text is compiled when `value` runs; a syntax error is a runtime error that `try` catches.

## Examples

```xtalk
on demo n
  put 4 into x
  put value("x * n + 1")
end demo
demo 3
```

```output
13
```

## Related

[`do`](do.command.md)
