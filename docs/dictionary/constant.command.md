---
name: constant
type: command
layer: core syntax
status: built
synonyms:
rules: CST-1
compat: LiveCode
platforms: all
---

# constant

Names a value that can't be changed.

## Syntax

```syntax
constant <name> = <value> [, <name> = <value> ...]
```

## Description

The value is quoted text, a number (perhaps negative), a built-in constant such as `tab` or `empty`, or a constant declared before it. Outside handlers, a constant holds for the rest of the script, every handler after it included. Inside a handler, it holds to the end of that handler. Putting a value into a constant is an error (CST-1).

An object's script may declare constants outside its handlers, next to its `local` declarations. So may a `part` definition, where they hold to its end.

## Examples

```xtalk
constant kGreeting = "Hello", kTimes = 2
on greet pName
  repeat kTimes
    put kGreeting && pName
  end repeat
end greet
greet "Ada"
```

```output
Hello Ada
Hello Ada
```

## Related

[`local`](local.command.md), [`constants`](empty.constant.md)
