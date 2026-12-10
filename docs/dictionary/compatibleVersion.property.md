---
name: compatibleVersion
type: property
layer: object model
status: built
synonyms:
rules: VER-4
compat: libreXTalk
platforms: all
---

# compatibleVersion

The version a stack's scripts see as `the version`: empty for libreXTalk's own.

## Syntax

```syntax
set the compatibleVersion of <stack> to <version>
the compatibleVersion of <stack>
```

## Description

Scripts written for another engine check its version before using what it has: MetaCard's IDE stops unless `the version` is 3.5 or more. A stack imported from MetaCard, LiveCode, or OpenXTalk gets the version of the engine that saved it, so those checks pass as they did there; its substacks share it. Set it to empty, and the stack's scripts see libreXTalk's own version.

A stack file records only its format, so the version is the newest that saved that format:

| file format | compatibleVersion |
|---|---|
| 2.4 and MetaCard's older ones | 2.6 |
| 2.7 | 5.0 |
| 5.5 | 6.7 |
| 7.0 | 7.1 |
| 8.0 | 8.0 |
| 8.1 | 9.7.1 |

`the version of the interpreter` and `the xionVersion` are always libreXTalk's own. A script that isn't in a stack, such as the Message Box's, sees libreXTalk's own too.

## Examples

```xtalk
set the compatibleVersion of this stack to "5.0"
put the compatibleVersion of this stack
```

```output
5.0
```

## Related

[`version`](version.function.md)
