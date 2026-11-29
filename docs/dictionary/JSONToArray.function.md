---
name: JSONToArray
type: function
layer: engine
status: built
synonyms:
rules: JSN-1, JSN-2
compat: OpenXTalk (mergJSON)
platforms: all
---

# JSONToArray

Reads JSON text into an array.

## Syntax

```syntax
JSONToArray(<json>)
```

## Description

Objects and arrays become arrays (JSON arrays with keys 1 to n). Numbers keep their exact digits, booleans become true and false, and null becomes empty. Bad JSON is an error with its line and column. Keys ignore case.

## Examples

```xtalk
put JSONToArray("[10, 20]") into a
put a[2]
```

```output
20
```

## Related

[`ArrayToJSON`](ArrayToJSON.function.md), [`JSON`](JSON.function.md)
