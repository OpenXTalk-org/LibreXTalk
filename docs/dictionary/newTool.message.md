---
name: newTool
type: message
layer: object model
status: built
synonyms:
rules: EDM-1
compat: LiveCode
platforms: all
---

# newTool

Sent to the object whose script chose another tool, unless messages are locked.

## Syntax

```syntax
on newTool <name>
```

## Description

The name comes without the word `tool`: `browse`, `pointer`. A front script sees the message whichever object chose.

## Examples

```xtalk
set the script of this card to "on newTool pTool; put pTool; end newTool"
choose pointer tool
```

```output
pointer
```

## Related

[`choose`](choose.command.md), [`insert script`](insert-script.command.md)
