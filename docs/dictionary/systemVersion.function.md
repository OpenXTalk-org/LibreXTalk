---
name: systemVersion
type: function
layer: standard library, host
status: built
synonyms:
rules: LIB-4, LIB-5
compat: LiveCode
platforms: all
---

# systemVersion

The operating system's version, as the host reports it; empty when it doesn't know.

## Syntax

```syntax
the systemVersion
systemVersion()
```

## Description

On macOS, the product version (`15.1`); elsewhere on Unix, the kernel release.

## Examples

```xtalk norun
put the systemVersion
```

## Related

[`systemAppearance`](systemAppearance.function.md)
