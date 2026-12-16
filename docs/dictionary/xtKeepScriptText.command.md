---
name: xtKeepScriptText
type: command
layer: standard library
category: ide
status: built
synonyms: xtReadScriptText, xtPageScriptText, xtScriptTextChanged, xtUseScriptText
rules: IDE-7
compat:
platforms: all
---

# xtKeepScriptText

Keeps the global `scriptTextFont` and `scriptTextSize` for the IDE's next sessions.

## Syntax

```syntax
xtKeepScriptText
```

## Description

They are kept in the storage of the IDE's page, which the IDE reads as it starts (`xtReadScriptText`); where there is no page, as in `xt`, nothing is kept. Only this command keeps them, so a stack that sets them changes the running session alone.

`xtScriptTextChanged` is called when either property is set, and gives the open editors' fields their font and size again with `xtUseScriptText`.

## Examples

```xtalk norun
set the scriptTextSize to 14
xtKeepScriptText
```

## Related

[`scriptTextFont`](scriptTextFont.property.md)
