---
name: exit
type: command
layer: core syntax
status: built
synonyms:
rules:
compat: HyperCard, LiveCode
platforms: all
---

# exit

Leaves a repeat loop, the current handler, or everything.

## Syntax

```syntax
exit repeat
exit <handlerName>
exit to top
```

## Description

`exit to HyperCard` is accepted for `exit to top`.

## Examples

```xtalk
on demo
  repeat forever
    exit repeat
  end repeat
  put "out of the loop"
  exit demo
  put "never"
end demo
demo
```

```output
out of the loop
```

## Related

[`repeat`](repeat.control.md), [`return`](return.command.md)
