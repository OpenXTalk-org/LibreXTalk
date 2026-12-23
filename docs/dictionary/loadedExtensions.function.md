---
name: loadedExtensions
type: function
layer: engine
status: built
synonyms: loadedPackages
rules: PRT-14, PKG-11
compat: LiveCode, OpenXTalk
platforms: all
---

# loadedExtensions

The loaded packages and the kinds of part registered by an identifier, one a line, in order.

## Syntax

```syntax
the loadedExtensions
the loadedPackages
```

## Description

A part kind declared with `kind "<identifier>"` ([`part`](part.control.md)) is registered by that identifier, and `create widget as "<identifier>"` makes one. `the loadedExtensions` lists those identifiers, so a script can check that a kind is there before making one. The ids of the packages [`load extension`](load-extension.command.md) loaded are listed too.

`the loadedPackages` lists only the loaded packages.

## Examples

```xtalk
if "com.livecode.widget.svgpath" is among the lines of the loadedExtensions then put "svg icons"
```

```output
svg icons
```

## Related

[`create`](create.command.md), [`load extension`](load-extension.command.md), [`packageInfo`](packageInfo.function.md)
