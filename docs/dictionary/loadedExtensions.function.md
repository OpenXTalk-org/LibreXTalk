---
name: loadedExtensions
type: function
layer: engine
status: built
synonyms:
rules: PRT-14
compat: LiveCode, OpenXTalk
platforms: all
---

# loadedExtensions

The kinds of part registered by an identifier, one a line, in order.

## Syntax

```syntax
the loadedExtensions
```

## Description

A part kind declared with `kind "<identifier>"` ([`part`](part.control.md)) is registered by that identifier, and `create widget as "<identifier>"` makes one. `the loadedExtensions` lists those identifiers, so a script can check that a kind is there before making one.

## Examples

```xtalk
if "com.livecode.widget.svgpath" is among the lines of the loadedExtensions then put "svg icons"
```

```output
svg icons
```

## Related

[`create`](create.command.md)
