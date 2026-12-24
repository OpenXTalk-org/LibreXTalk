---
name: version
type: function
layer: core syntax
status: built
synonyms: xionVersion
rules: VER-1, VER-3, VER-4, EXP-14
compat: HyperCard, LiveCode, OpenXION
platforms: all
---

# version

The version of libreXTalk running the script.

## Syntax

```syntax
the version
the version of the interpreter
the [short] version of HyperCard
the xionVersion
```

## Description

All four forms give this build's own version number (maintainer, 2026-12-05), not a number imitating another product's (VER-1). It starts with the year's two digits (maintainer, 2026-12-10): 26.0, then 26.0.1 for a fix; a testing build adds its label, as in 26.0-alpha.1.

A script in a stack with a [`compatibleVersion`](compatibleVersion.property.md) sees that instead, from `the version` and `the version of HyperCard` (VER-4): a stack imported from MetaCard, LiveCode, or OpenXTalk sees the version of the engine that saved it, so its checks take the paths written for that engine. `the version of the interpreter` and `the xionVersion` are always this build's. `the version of the interpreter` and `the xionVersion` are OpenXION's forms; `the version of HyperCard` and `the short version of HyperCard` are HyperCard's, where "HyperCard" names the program running the stack (VER-3).

Old scripts compare the version to decide what they can use (`if the version < 2.3 then ...`). A version such as `26.0.1` is not one number, so `<` and `>` compare it as text.

`the version of` an object is that object's own property, if it has one.

## Examples

```xtalk
put the version is the xionVersion
```

```output
true
```

## Related

[`interpreter`](interpreter.object.md), [`systemVersion`](systemVersion.function.md), [`platform`](platform.function.md)
