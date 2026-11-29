---
name: compress
type: function
layer: standard library
status: built
synonyms:
rules: ZIP-1, LIB-6
compat: LiveCode
platforms: all
---

# compress

Data compressed as gzip.

## Syntax

```syntax
compress(<data>)
```

## Description

The result is gzip data, as LiveCode's is: it opens with `gunzip` and other tools. The same input always gives the same output (no file name or time is stored). Text is compressed as its bytes (one byte per character when every character is 0 to 255, else UTF-8). A native function in the standard library, from the `xt-compress` module: a program built without it has no `compress`.

## Examples

```xtalk
put "the quick brown fox " & "the quick brown fox " & "the quick brown fox " into t
put the number of bytes in compress(t) < the number of bytes in t
put decompress(compress("hello"))
```

```output
true
hello
```

## Related

[`decompress`](decompress.function.md), [`base64Encode`](base64Encode.function.md)
