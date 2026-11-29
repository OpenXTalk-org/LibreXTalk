---
name: name
type: property
layer: object model
status: built
synonyms: short name, long name, abbreviated name
rules: NAM-1
compat: HyperCard, LiveCode
platforms: all
---

# name

An object's name, in short, abbreviated, or long form.

## Syntax

```syntax
the [short | long | abbreviated] name of <object>
set the name of <object> to <text>
```

## Description

| form | example |
|---|---|
| `the name`, `the abbreviated name` | `button "OK"` |
| `the short name` | `OK` |
| `the long name` | `button "OK" of group "G" of card "Main" of stack "Untitled"` |

The long name ends with the stack's file name once it has been saved. An object with no name uses its abbreviated id (`card id 2`) instead. Names are not unique: a reference by name finds the first match, ignoring case. These are LiveCode's forms, as remembered; check against OXT's documentation.

## Examples

```xtalk
create button "OK"
put the name of button "OK"
put the short name of button "OK"
set the name of button "OK" to "Cancel"
put the short name of button 1
```

```output
button "OK"
OK
Cancel
```

## Related

[`id`](id.property.md), [`button`](button.object.md)
