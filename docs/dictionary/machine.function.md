---
name: machine
type: function
layer: engine, host
status: built
synonyms:
rules: SYS-7
compat: LiveCode, OpenXTalk
platforms: all
---

# machine

What kind of computer this is.

## Syntax

```syntax
the machine
machine()
```

## Description

On macOS it is Apple's name for the model, such as `MacBookPro18,1`; on Linux and Windows, the kind of processor as the system names it, such as `x86_64` or `AMD64`. For the processor on every system, use `the processor`.

It is empty in a web page: a browser doesn't tell a page what computer it runs on.

## Examples

```xtalk norun
put the machine
```

```output
MacBookPro18,1
```

## Related

[`processor`](processor.function.md), [`platform`](platform.function.md), [`hostName`](hostName.function.md)
