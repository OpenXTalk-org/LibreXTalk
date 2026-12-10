---
name: getProp
type: control
layer: core syntax, object model
status: built
synonyms:
rules: PRP-5, PRP-7, PRP-11, PRP-12, PRP-13
compat: LiveCode, OpenXTalk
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

`the mySet["size"] of button 1` goes to `getProp mySet[pKey]`, or to LiveCode's plain `getProp mySet pKey`: either way the key is the first parameter, and passing reads that element (PRP-11). While `the lockMessages` is true, no getProp handler runs for a custom property, so a script can read the stored value (PRP-12); a part's own handlers, such as an SVG icon's `iconPath`, still run (PRP-13).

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
