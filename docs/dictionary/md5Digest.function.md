---
name: md5Digest
type: function
layer: engine
status: built
synonyms:
rules: DIG-1
compat: LiveCode, OpenXTalk
platforms: all
---

# md5Digest

The MD5 digest of data: 16 bytes that change when the data does.

## Syntax

```syntax
md5Digest(<data>)
```

## Description

The result is binary data; `base64Encode` makes text of it. Encode text with `textEncode` first if it may hold more than plain letters. MD5 is broken as protection: use it to notice accidents, or to match other programs, not for security.

## Examples

```xtalk
put base64Encode(md5Digest("hello"))
```

```output
XUFAKrxLKna5cZ2REBfFkg==
```

## Related

[`sha1Digest`](sha1Digest.function.md), [`messageDigest`](messageDigest.function.md), [`uuid`](uuid.function.md)
