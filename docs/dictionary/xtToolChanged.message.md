---
name: xtToolChanged
type: message
layer: standard library
category: ide
status: built
synonyms:
rules: TL-7
compat:
platforms: all
---

# xtToolChanged

Says that the tool in use has changed, so a palette can show it.

## Syntax

```syntax
on xtToolChanged
```

## Description

The engine sends `xtToolChanged` to the current card whenever `the tool` changes, from a palette, a menu, or a script. The standard library's handler tells the Tools palette, so nothing has to ask again and again which tool is in use.

A palette of your own can handle it in a front script or a library; `pass xtToolChanged` keeps the Tools palette right too. `newTool` goes only to the object whose script chose the tool.

## Examples

```xtalk
set the script of this card to "on xtToolChanged; put the tool; end xtToolChanged"
choose button tool
choose browse tool
```

```output
button tool
browse tool
```

## Related

[`choose`](choose.command.md)
