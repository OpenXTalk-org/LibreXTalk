---
name: uuid
type: function
layer: engine, host
status: built
synonyms:
rules: RND-2
compat: LiveCode, OpenXTalk
platforms: all
---

# uuid

A universally unique identifier: 36 characters that no other thing will have.

## Syntax

```syntax
uuid()
uuid("random")
uuid("md5" | "sha1", <namespace>, <name>)
```

## Description

With no type it is random. With `md5` or `sha1` it is made from a namespace, itself a UUID, and a name, so the same two always give the same identifier.

An identifier made from a name has two bytes in another order than the standard's, because OpenXTalk's has: a script finds again what it stored there, but other programs make a different one from the same name.

## Examples

```xtalk
put the length of uuid()
put char 15 of uuid()
put uuid("sha1", "6ba7b810-9dad-11d1-80b4-00c04fd430c8", "x")
```

```output
36
4
05b16a01-46c6-5d96-bd6e-c6dfb4a1427a
```

## Related

[`randomBytes`](randomBytes.function.md), [`md5Digest`](md5Digest.function.md)
