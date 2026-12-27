---
name: liveResizing
type: property
layer: object model
status: built
synonyms:
rules: WIN-56
compat: LiveCode, OpenXTalk
platforms: all
---

# liveResizing

Kept for old stacks: a window always shows its changes while it is resized. Applies to: stacks (false at first).

## Syntax

```syntax
set the liveResizing of <stack> to true | false
get the liveResizing of <stack>
```

## Description

It changes nothing, as in OpenXTalk, whose windows always resize live.

## Examples

```xtalk
put the liveResizing of this stack
```

```output
false
```

## Related

[`resizable`](resizable.property.md)
