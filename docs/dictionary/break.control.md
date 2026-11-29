---
name: break
type: control
layer: core syntax
status: built
synonyms:
rules: CTL-9
compat: LiveCode
platforms: all
---

# break

Leaves the innermost switch.

## Syntax

```syntax
break
```

## Description

`break` is a word only inside a `switch`.

## Examples

```xtalk
switch 1
  case 1
    put "one"
    break
  case 2
    put "two"
end switch
```

```output
one
```

## Related

[`switch`](switch.control.md)
