---
name: set
type: command
layer: core syntax, engine, object model
status: built
synonyms:
rules: PRP-6, PRP-7, PRP-15
compat: HyperCard, LiveCode
platforms: all
---

# set

Sets a property of an object, or a global property such as the itemDelimiter.

## Syntax

```syntax
set the <property> of <object> to <value>
set the <property> to <value>
set the "<property>" of <object> to <value>
set <property>[<key>] of <object> to <value>
```

## Description

Setting a built-in property checks the value (booleans must be true or false, colors must be colors). Setting a property an object doesn't have creates a custom property. A custom property goes to a `setProp` handler first. With no object, `set the itemDelimiter` is built in, and any other name goes to a `setProp` handler on the message path or in the standard library.

A property's name can be in a variable: with `textSize` in `tProp`, `set the tProp of field 1 to 24` sets its textSize, and `the tProp of field 1` reads it. The name of a built-in property is always that property, whatever a variable by the same name holds. When the variable is empty, nothing is set.

## Examples

```xtalk
create button "OK"
set the label of button "OK" to "Okay"
put the label of button "OK"
set the itemDelimiter to ";"
put item 2 of "a;b"
```

```output
Okay
b
```

## Related

[`setProp`](setProp.control.md), [`itemDelimiter`](itemDelimiter.property.md)
