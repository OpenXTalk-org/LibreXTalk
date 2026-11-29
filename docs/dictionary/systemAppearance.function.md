---
name: systemAppearance
type: function
layer: standard library, host
status: built
synonyms: sysAppearance
rules: LIB-3, LIB-4, LIB-5
compat: libreXTalk
platforms: all
---

# systemAppearance

Light or dark: the system's appearance, as the host reports it; empty when the host doesn't know.

## Syntax

```syntax
the systemAppearance
systemAppearance()
```

## Description

Written in xTalk in the standard library (`stdlib/system.xt`); a script's own `systemAppearance` handler overrides it. The `xt` program asks macOS; a web page reports the browser's light or dark setting.

## Examples

```xtalk
put "[" & the systemAppearance & "]"
```

```output
[]
```

## Related

[`stackAppearance`](stackAppearance.property.md), [`systemVersion`](systemVersion.function.md)
