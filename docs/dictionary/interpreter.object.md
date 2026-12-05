---
name: interpreter
type: object
layer: core syntax
status: partial
synonyms: xionName
rules: VER-1, VER-2
compat: OpenXION
platforms: all
---

# interpreter

What runs the script: libreXTalk itself, as OpenXION names it.

## Syntax

```syntax
the interpreter
the name of the interpreter
the version of the interpreter
the xionName
```

## Description

`the interpreter`, `the name of the interpreter`, and `the xionName` give `libreXTalk` (VER-2); `the version of the interpreter` gives this build's version, as [`the version`](version.function.md) does (VER-1).

In OpenXION the interpreter is an object with more properties (the number format, the item delimiter, and others), and a message can be sent or passed straight to it. Only its name and version are built here.

## Examples

```xtalk
put the name of the interpreter
put the xionName
```

```output
libreXTalk
libreXTalk
```

## Related

[`version`](version.function.md), [`platform`](platform.function.md)
