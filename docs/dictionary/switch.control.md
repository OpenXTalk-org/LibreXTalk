---
name: switch
type: control
layer: core syntax
status: built
synonyms:
rules: CTL-9
compat: LiveCode
platforms: all
---

# switch

Chooses among cases by value, or by the first true condition.

## Syntax

```syntax
switch <expression>
  case <value>
    <statements>
    [break]
  [default
    <statements>]
end switch
switch
  case <condition>
    <statements>
end switch
```

## Description

Values are compared as `=` does: text ignoring case, numbers by value. Statements fall through into the next case until `break`. At most one `default`, taken when nothing matches.

## Examples

```xtalk
put "sun" into d
switch d
  case "sat"
  case "sun"
    put "weekend"
    break
  default
    put "weekday"
end switch
```

```output
weekend
```

## Related

[`break`](break.control.md), [`if`](if.control.md)
