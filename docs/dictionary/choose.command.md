---
name: choose
type: command
layer: engine
status: partial
synonyms: tool
rules: TL-1, EDM-1
compat: HyperCard, LiveCode
platforms: all
---

# choose

Chooses a tool, as HyperCard and LiveCode scripts do: `choose browse tool`, `choose pointer tool`. `the tool` gives the current one, and can be set.

## Syntax

```syntax
choose <name> tool
set the tool to <name>
```

## Description

Choosing another tool sends `newTool`. libreXTalk has no editing tools yet, so the choice is otherwise only remembered; scripts that choose a tool still run.

## Examples

```xtalk
choose pointer tool
put the tool
```

```output
pointer tool
```

## Related

[`newTool`](newTool.message.md)
