---
name: platform
type: function
layer: engine
status: built
synonyms:
rules: PLT-1
compat: LiveCode
platforms: all
---

# platform

The platform the engine was built for: macOS, Windows, Linux, Unix, iOS, Android, HTML5, or WASI.

## Syntax

```syntax
the platform
```

## Description

Compared without regard to case.

## Examples

```xtalk norun
put the platform
```

```output
macOS
```

## Related

[`processor`](processor.function.md)
