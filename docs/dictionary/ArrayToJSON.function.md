---
name: ArrayToJSON
type: function
layer: engine
status: built
synonyms:
rules: JSN-3, JSN-4
compat: OpenXTalk (mergJSON)
platforms: all
---

# ArrayToJSON

Writes an array as JSON text, minified or prettified.

## Syntax

```syntax
ArrayToJSON(<value> [, <forceRootType> [, <pretty>]])
```

## Description

An array with keys 1 to n becomes a JSON array; any other array a JSON object. `forceRootType` is `object`, `array`, or empty; `pretty` is true for one entry per line.

## Examples

```xtalk
put ArrayToJSON({"a": 1, "b": [true, "x"]})
```

```output
{"a":1,"b":[true,"x"]}
```

## Related

[`JSONToArray`](JSONToArray.function.md), [`JSON`](JSON.function.md)
