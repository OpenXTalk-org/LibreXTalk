---
name: setProp
type: control
layer: core syntax, object model
status: built
synonyms:
rules: PRP-6, PRP-7
compat: LiveCode
platforms: all
---

# setProp

Defines a handler that decides what happens when a custom property is set.

## Syntax

```syntax
setProp <property> <newValue>
  <statements>
  [pass <property>]
end <property>
```

## Description

The value is stored only if the handler passes the message or no handler takes it, so a handler can check, change, or refuse a value.

## Examples

```xtalk
create button "B"
set the script of button "B" to "setProp count v; if v < 0 then exit count; pass count; end count"
set the count of button "B" to 5
set the count of button "B" to -1
put the count of button "B"
```

```output
5
```

## Related

[`getProp`](getProp.control.md)
