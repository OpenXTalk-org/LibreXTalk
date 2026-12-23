---
name: properties
type: property
layer: object model
status: built
synonyms:
rules: PRP-2
compat: LiveCode
platforms: all
---

# properties

An array of an object's stored properties, custom ones included, and its id, without the script.

## Syntax

```syntax
the properties of <object>
set the properties of <object> to <array>
```

## Description

Setting it sets each property in the array, skipping `id`, so the array from one object can be set onto another.

## Examples

```xtalk
create button "A"
set the label of button "A" to "Go"
create button "B"
set the properties of button "B" to the properties of button "A"
put the label of button 2
```

```output
Go
```

## Related

[`JSON`](JSON.function.md), [`customProperties`](customProperties.property.md), [`customKeys`](customKeys.property.md)
