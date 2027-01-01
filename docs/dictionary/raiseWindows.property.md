---
name: raiseWindows
type: property
layer: engine
status: partial
synonyms:
rules: WIN-58
compat: LiveCode, OpenXTalk
platforms: all
---

# raiseWindows

Whether all of a program's windows come forward together.

## Syntax

```syntax
the raiseWindows
set the raiseWindows to {true | false}
```

## Description

Kept, so that scripts that set it run, but nothing uses it yet. In a web page every stack is in the one window, so they always come forward together.

## Examples

```xtalk
set the raiseWindows to true
put the raiseWindows
```

```output
true
```

## Related

[`hidePalettes`](hidePalettes.property.md)
