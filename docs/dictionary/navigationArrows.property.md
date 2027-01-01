---
name: navigationArrows
type: property
layer: engine, backend
status: built
synonyms: 
rules: KEY-16
compat: LiveCode, OpenXTalk
platforms: all
---

# navigationArrows

Whether the left and right arrow keys go to the previous and next card.

## Syntax

```syntax
the navigationArrows
set the navigationArrows to true | false
```

## Description

True at first. Set it to false in a stack that uses the arrow keys itself. `arrowKey` is sent either way.

## Examples

```xtalk
put the navigationArrows
set the navigationArrows to false
put the navigationArrows
```

```output
true
false
```

## Related

[`arrowKey`](arrowKey.message.md), [`go`](go.command.md)
