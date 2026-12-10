---
name: setProp
type: control
layer: core syntax, object model
status: built
synonyms:
rules: PRP-6, PRP-7, PRP-11, PRP-12
compat: LiveCode, OpenXTalk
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
setProp <propertySet>[<key>] <newValue>
```

## Description

The value is stored only if the handler passes the message or no handler takes it, so a handler can check, change, or refuse a value.

For a property set's keys, `set the mySet["size"] of button 1 to 5` goes to `setProp mySet[pKey] pValue`, the key named in brackets: the handler gets the key, then the value, and passing stores only that element (PRP-11). A plain `setProp mySet pValue` gets the value alone. While `the lockMessages` is true, no setProp handler runs for a custom property (PRP-12).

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
