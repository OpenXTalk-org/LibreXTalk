---
name: on
type: control
layer: core syntax
status: built
synonyms: command
rules: HND-13, HND-16, HND-17, HND-19, HND-20
compat: HyperCard, LiveCode
platforms: all
---

# on

Defines a command handler: what happens when a message of that name arrives.

## Syntax

```syntax
[private] on <name> [[@]<param> [, [@]<param> ...]]
  <statements>
end <name>
```

## Description

`command` is a synonym for `on`, as in LiveCode and OpenXTalk: `command greet pName ... end greet` (HND-13).

`private command greet` and `private function f` mark a handler as meant only for the script it is in, as in LiveCode (HND-19). libreXTalk reads the mark and remembers it, but does not enforce it yet: a private handler is still found along the message path like any other.

A parameter written `@pName` is a **reference parameter** (HND-16). When the caller passes a variable, the handler's final value of the parameter is written back into that variable when the handler returns. This is copy in and copy out, which differs from LiveCode's true reference only if the handler also reaches the same variable as a global. Any other argument, such as a number or an expression, is passed as an ordinary value. The same works for `function` handlers.

A command with a negative first argument, `setHome -100,50`, is a call. The minus sign must touch the number or name and follow a space (HND-17), while `x - 1` and `x-1` stay subtractions.

Handler names ignore case. If one script, or one `part` definition, has two handlers with the same name, the last one is used and the host gets a warning (HND-20); `xt run --warnings` shows it. A command and a function with the same name clash too.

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
