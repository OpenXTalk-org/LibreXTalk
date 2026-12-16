---
name: scriptTextFont
type: property
layer: engine
status: built
synonyms:
rules: IDE-7
compat: HyperCard, OpenXTalk
platforms: all
---

# scriptTextFont

The font scripts are shown in wherever they are edited: the Script Editor and the Message Box. `Menlo` at first.

## Syntax

```syntax
set the scriptTextFont [of <stack>] to <font name>
the scriptTextFont [of <stack>]
```

## Description

Without a stack it is the global setting, as in HyperCard. A stack's own (libreXTalk's addition) comes first in that stack, and empty goes back to the global one. Open editors change at once.

The setting lasts for the session; [`xtKeepScriptText`](xtKeepScriptText.command.md) keeps it for the next ones.

## Examples

```xtalk
set the scriptTextFont to "Courier"
put the scriptTextFont
```

```output
Courier
```

## Related

[`scriptTextSize`](scriptTextSize.property.md), [`textFont`](textFont.property.md)
