---
name: scrollbar
type: object
layer: object model
status: built
synonyms: scrollbars, sb, sbs
rules: SLD-1, SCB-1, SCB-3, SCB-5
compat: HyperCard, LiveCode
platforms: all
---

# scrollbar

A scrollbar, slider, or progress bar, by its `style`: `scrollbar` (a groove with a long thumb, whose length is its [`thumbSize`](thumbSize.property.md)), `scale` (a round thumb on a thin track, filled in the accent color or its own `hiliteColor`, which can [`showValue`](showValue.property.md)), or `progress` (a filled bar with no thumb). Moving it sends [`scrollbarDrag`](scrollbarDrag.message.md), or the message of the step it took ([`lineIncrement`](lineIncrement.property.md)).

## Syntax

```syntax
scrollbar <number or name>
scrollbar id <id> [of stack <stack>]
<ordinal> scrollbar
scrollbar <n> of <object>
```

## Examples

```xtalk
create scrollbar "S"
put the endValue of scrollbar "S"
```

```output
100
```

## Related

[`create`](create.command.md), [`delete`](delete.command.md)
