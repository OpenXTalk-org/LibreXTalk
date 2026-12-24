---
name: version
type: function
layer: core syntax
status: built
synonyms: xionVersion
rules: VER-1, VER-3, VER-4, VER-5, VER-6, VER-7, EXP-14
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
the long version [of HyperCard]
the [long] version of <stack>
the xionVersion
```

## Description

All four forms give this build's own version number (maintainer, 2026-12-05), not a number imitating another product's (VER-1). It starts with the year's two digits (maintainer, 2026-12-10): 26.0, then 26.0.1 for a fix; a testing build adds its label, as in 26.0-alpha.1.

A script in a stack with a [`compatibleVersion`](compatibleVersion.property.md) sees that instead, from `the version` and `the version of HyperCard` (VER-4): a stack imported from MetaCard, LiveCode, or OpenXTalk sees the version of the engine that saved it, so its checks take the paths written for that engine. `the version of the interpreter` and `the xionVersion` are always this build's. `the version of the interpreter` and `the xionVersion` are OpenXION's forms; `the version of HyperCard` and `the short version of HyperCard` are HyperCard's, where "HyperCard" names the program running the stack (VER-3).

Old scripts compare the version to decide what they can use (`if the version < 2.3 then ...`). A version such as `26.0.1` is not one number, so `<` and `>` compare it as text.

`the long version` is the same version in HyperCard's 8-digit form, which compares as a number (VER-5): two digits for the major version, one each for the minor and the fix, then the stage (20 development, 40 alpha, 60 beta, 80 final) and two digits for the release. HyperCard 2.2 is `02208000`; libreXTalk 26.0.0-beta.4 is `26006004`.

`the version of` an object is that object's own property, if it has one. A stack imported from HyperCard keeps HyperCard's five items (VER-6): the versions that made it, last compacted it, first changed it since then, and last changed it, in the 8-digit form (`00000000` for one before 1.2), and when it was last changed, which the file doesn't hold, so that item is empty. A stack imported from MetaCard, LiveCode, or OpenXTalk has only the fourth, the engine that last saved it (`,,,07108000,` for a 7.1 file), as its file says no more. Saving a stack fills in all five (VER-7): the version that made it stays (this one, for a stack made here), the next three become this version, as each save writes the whole file, which is what compacting did in HyperCard, and the fifth is when it was saved, in [`the seconds`](seconds.function.md). `the long version of` a stack is the same.

## Examples

```xtalk
put the version is the xionVersion
```

```output
true
```

```xtalk
put the length of the long version
```

```output
8
```

## Related

[`interpreter`](interpreter.object.md), [`systemVersion`](systemVersion.function.md), [`platform`](platform.function.md)
