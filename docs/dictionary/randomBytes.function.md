---
name: randomBytes
type: function
layer: engine, host
status: built
synonyms:
rules: RND-1
compat: LiveCode, OpenXTalk
platforms: all
---

# randomBytes

Random bytes no one can guess, for keys and tokens.

## Syntax

```syntax
randomBytes(<count>)
```

## Description

The bytes come from the system's own secure random numbers, or the browser's. A program that embeds the engine without them gets a warning. For games and samples, use `random` and `any`.

## Examples

```xtalk
put the number of bytes of randomBytes(16)
```

```output
16
```

## Related

[`random`](random.function.md), [`uuid`](uuid.function.md), [`messageDigest`](messageDigest.function.md)
