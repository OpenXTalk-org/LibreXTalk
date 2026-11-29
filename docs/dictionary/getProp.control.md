---
name: getProp
type: control
layer: core syntax, object model
status: built
synonyms:
rules: PRP-5, PRP-7
compat: LiveCode
platforms: all
---

# getProp

Defines a handler that answers when a custom property is read.

## Syntax

```syntax
getProp <property>
  <statements>
  return <value>
end <property>
```

## Description

Reading the custom property sends `getProp` along the object's message path; the handler's return value is the property. If it passes the message, or no handler takes it, the stored value is read. Built-in properties never go to handlers. Inside its own handler, reading the property gets the stored value.

## Examples

```xtalk
create button "B"
set the score of button "B" to 7
set the script of button "B" to "getProp doubled; return the score of me * 2; end doubled"
put the doubled of button "B"
```

```output
14
```

## Related

[`setProp`](setProp.control.md), [`set`](set.command.md)
