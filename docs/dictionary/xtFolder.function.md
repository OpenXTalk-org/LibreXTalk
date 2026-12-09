---
name: xtFolder
type: function
layer: standard library
category: ide
status: built
synonyms:
rules: IDE-2
compat:
platforms: all
---

# xtFolder

The IDE's own folder of a kind: where it, and its add-ons, keep files.

## Syntax

```syntax
xtFolder(<kind>)
```

## Description

`xtFolder("preferences")` is for settings and what a person would miss if it were lost; `xtFolder("support")` is for what can be made again, such as caches. Each is the system's folder of that kind ([`specialFolderPath`](specialFolderPath.function.md)) with `libreXTalk` inside it, made the first time it's asked for. Where the program has no such folder, it is empty.

In a web page they are `/preferences/libreXTalk` and `/support/libreXTalk`; files written there are kept in the browser's storage, so they are still there on the next visit.

## Examples

```xtalk
put xtFolder("no such kind") is empty
```

```output
true
```

## Related

[`specialFolderPath`](specialFolderPath.function.md)
