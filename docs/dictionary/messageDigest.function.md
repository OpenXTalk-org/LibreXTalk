---
name: messageDigest
type: function
layer: engine
status: built
synonyms:
rules: DIG-1
compat: LiveCode, OpenXTalk
platforms: all
---

# messageDigest

A digest of data, of the kind you name.

## Syntax

```syntax
messageDigest(<data>, <kind>)
```

## Description

The kinds are `MD5`, `SHA-1`, `SHA-224`, `SHA-256`, `SHA-384`, `SHA-512`, `SHA3-224`, `SHA3-256`, `SHA3-384`, and `SHA3-512`. The result is binary data; `base64Encode` makes text of it. A digest alone is not a safe way to keep passwords.

## Examples

```xtalk
put base64Encode(messageDigest("abc", "SHA-256"))
```

```output
ungWv48Bz+pBQUDeXa4iI7ADYaOWF3qctBD/YfIAFa0=
```

## Related

[`md5Digest`](md5Digest.function.md), [`sha1Digest`](sha1Digest.function.md), [`textEncode`](textEncode.function.md), [`randomBytes`](randomBytes.function.md)
