---
name: urlDecode
type: function
layer: engine
status: built
synonyms:
rules: URL-6
compat: LiveCode
platforms: all
---

# urlDecode

Turns URL-encoded text back into what it was.

## Syntax

```syntax
urlDecode(<text>)
```

## Description

`+` becomes a space and `%` with two hexadecimal digits the byte they give; a `%` without two hexadecimal digits after it stays as it is. The result is binary data, each byte one character; for text that was UTF-8, use `textDecode(urlDecode(t), "UTF-8")`.

## Examples

```xtalk
put urlDecode("fish+%26+chips")
```

```output
fish & chips
```

## Related

[`urlEncode`](urlEncode.function.md)
