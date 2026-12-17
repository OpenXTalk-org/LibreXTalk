---
name: altId
type: property
layer: object model
status: built
synonyms:
rules: PRT-17
compat: LiveCode, OpenXTalk
platforms: all
---

# altId

A second id a script may give an object, 0 until it does. Applies to: every control.

## Syntax

```syntax
the altId of <object>
set the altId of <object> to <number>
```

## Description

The engine doesn't use it: it is for scripts that keep their own numbers, such as stacks brought over from older ones that looked up icons by a number of their own.

## Examples

```xtalk
create button "B"
put the altId of button "B"
set the altId of button "B" to 128
put the altId of button "B"
```

```output
0
128
```

## Related

[`id`](id.property.md)
