---
name: scriptTextSize
type: property
layer: engine
status: built
synonyms:
rules: IDE-7
compat: HyperCard, OpenXTalk
platforms: all
---

# scriptTextSize

The text size scripts are shown in wherever they are edited: the Script Editor and the Message Box. 12 at first.

## Syntax

```syntax
set the scriptTextSize [of <stack>] to <size>
the scriptTextSize [of <stack>]
```

## Description

It works as [`scriptTextFont`](scriptTextFont.property.md) does: a global setting, which a stack's own comes before.

## Examples

```xtalk
set the scriptTextSize to 14
put the scriptTextSize
```

```output
14
```

## Related

[`scriptTextFont`](scriptTextFont.property.md), [`textSize`](textSize.property.md)
