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
on <name> [[@]<param> [, [@]<param> ...]]
  <statements>
end <name>
```

## Description

`command` is a synonym for `on`, as in LiveCode and OpenXTalk: `command greet pName ... end greet` (HND-13).

A parameter written `@pName` is a **reference parameter** (HND-16). When the caller passes a variable, the handler's final value of the parameter is written back into that variable when the handler returns. This is copy in and copy out, which differs from LiveCode's true reference only if the handler also reaches the same variable as a global. Any other argument, such as a number or an expression, is passed as an ordinary value. The same works for `function` handlers.

A command with a negative first argument, `setHome -100,50`, is a call. The minus sign must touch the number or name and follow a space (HND-17), while `x - 1` and `x-1` stay subtractions.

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
