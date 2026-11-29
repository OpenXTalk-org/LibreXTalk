---
name: open
type: command
layer: host, object model
status: built
synonyms:
rules: SFM-1 to SFM-6
compat: LiveCode
platforms: all
---

# open

Opens a stack file and goes to its first card.

## Syntax

```syntax
open stack <path>
```

## Description

Opening a file that is already open goes to that stack.

## Examples

```xtalk norun
open stack "demo.xtstack.html"
```

## Related

[`save`](save.command.md), [`close`](close.command.md)
