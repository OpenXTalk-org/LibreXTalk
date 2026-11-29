---
name: JSON
type: function
layer: engine
status: built
synonyms:
rules: JSN-5
compat: OpenXTalk
platforms: all
---

# JSON

A value as JSON: `the JSON of`, `the minified JSON of`, or `the prettified JSON of`.

## Syntax

```syntax
the [minified | prettified] JSON of <value>
```

## Description

`the JSON of` is minified. `pretty` is accepted for `prettified`. Works on `the properties of` an object too.

## Examples

```xtalk
put the JSON of ["a", "b"]
create button "OK"
put the properties of button "OK" into p
put p["name"]
```

```output
["a","b"]
OK
```

## Related

[`ArrayToJSON`](ArrayToJSON.function.md), [`properties`](properties.property.md)
