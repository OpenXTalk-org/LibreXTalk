---
name: value
type: function
layer: engine
status: built
synonyms:
rules: DO-2, DO-3, EXP-14
compat: HyperCard, LiveCode
platforms: all
---

# value

Evaluates xTalk text as an expression, with the current handler's variables.

## Syntax

```syntax
value(<expression text>)
value(<expression text>, <object>)
[the] value of <expression>
```

## Description

`value of x` and `the value of x` are HyperCard's way of writing `value(x)`; the text after `of` is an expression, never an object (EXP-14).

The text is compiled when `value` runs; a syntax error is a runtime error that `try` catches. With an object, the expression is worked out as if in that object's script: `me` is the object, and its script locals are visible.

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
