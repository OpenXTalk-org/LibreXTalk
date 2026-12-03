---
name: local
type: command
layer: core syntax, engine
status: built
synonyms:
rules: VAR-1, VAR-2, VAR-3, VAR-5, VAR-6
compat: LiveCode
platforms: all
---

# local

Declares local variables, which start empty or with the value given. Outside the handlers of an object's script, declares script locals shared by those handlers.

## Syntax

```syntax
local <name> [= <value>] [, <name> [= <value>] ...]
```

## Description

A comma left at the end of the line ends the list (VAR-3): `local a, b,` declares `a` and `b`.

A declared local starts empty instead of evaluating to its own name. Script locals keep their values between messages; their first values must be a number or quoted text, and setting the script resets them.

In a `part` definition, each instance has its own values (VAR-5). In a script file or at the prompt, a `local` outside the handlers is shared with all of them (VAR-6); its first value can be any expression, worked out when that line runs.

## Examples

```xtalk
on demo
  local tName, tCount = 3
  put "[" & tName & "]" && tCount
end demo
demo
```

```output
[] 3
```

```xtalk
create button "B"
set the script of button "B" to "local sClicks = 0" & return & "on mouseUp; add 1 to sClicks; put sClicks; end mouseUp"
send mouseUp to button "B"
send mouseUp to button "B"
```

```output
1
2
```

## Related

[`global`](global.command.md)
