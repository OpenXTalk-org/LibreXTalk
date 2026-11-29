---
name: hostInfo
type: function
layer: engine, host
status: built
synonyms:
rules: LIB-4
compat: libreXTalk
platforms: all
---

# hostInfo

Asks the host for system information. Only standard-library handlers may call it.

## Syntax

```syntax
hostInfo(<key>)
```

## Description

Keys so far: `appearance` and `systemVersion`. Anywhere else it is an error, so system information stays behind the library.

## Examples

```xtalk
try
  get hostInfo("appearance")
catch e
  put e
end try
```

```output
hostInfo() can only be used by the standard library
```

## Related

[`systemAppearance`](systemAppearance.function.md)
