---
name: customProperties
type: property
layer: object model
status: built
synonyms:
rules: PRP-14
compat: LiveCode
platforms: all
---

# customProperties

An object's custom properties as an array: each key a property's name, each element its value.

## Syntax

```syntax
the customProperties of <object>
set the customProperties of <object> to <array>
```

## Description

Only the properties a script made up are in it, as [`the customKeys`](customKeys.property.md) lists them. Setting it replaces them all: the object's custom properties become exactly the array's keys and values, and the others are deleted. Built-in properties don't change. Setting it to something that isn't an array is an error.

It is a way to copy a script's data from one object to another, or to keep it in a variable while working on it.

## Examples

```xtalk
create button "A"
set the uScore of button "A" to 5
create button "B"
set the customProperties of button "B" to the customProperties of button "A"
put the uScore of button "B"
```

```output
5
```

## Related

[`customKeys`](customKeys.property.md), [`properties`](properties.property.md)
