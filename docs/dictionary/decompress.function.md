---
name: decompress
type: function
layer: standard library
status: built
synonyms:
rules: ZIP-2, LIB-6
compat: LiveCode
platforms: all
---

# decompress

gzip data back to what was compressed.

## Syntax

```syntax
decompress(<gzip data>)
```

## Description

Reads gzip data from `compress` or from other tools. Data that is not gzip, is cut short, or doesn't match its checksum is an error that says which.

## Examples

```xtalk
put decompress(compress("hello"))
```

```output
hello
```

## Related

[`compress`](compress.function.md)
