---
name: sha1Digest
type: function
layer: engine
status: built
synonyms:
rules: DIG-1
compat: LiveCode, OpenXTalk
platforms: all
---

# sha1Digest

The SHA-1 digest of data: 20 bytes that change when the data does.

## Syntax

```syntax
sha1Digest(<data>)
```

## Description

The result is binary data; `base64Encode` makes text of it. SHA-1 is no longer safe as protection: for that, use `messageDigest` with `SHA-256` or `SHA3-256`.

## Examples

```xtalk
put base64Encode(sha1Digest("hello"))
```

```output
qvTGHdzF6KLavt4PO0gs2a6pQ00=
```

## Related

[`messageDigest`](messageDigest.function.md), [`md5Digest`](md5Digest.function.md)
