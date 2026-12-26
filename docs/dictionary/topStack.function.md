---
name: topStack
type: function
layer: engine
status: built
synonyms: topWindow
rules: WIN-1, WIN-19, WIN-47
compat: LiveCode
platforms: all
---

# topStack

The front open stack that isn't a palette.

## Syntax

```syntax
the topStack
```

## Description

A palette in front, such as the message box, doesn't count, as LiveCode's dictionary describes it (the front window of the lowest mode): the topStack is the stack the person works in. With only palettes open, it's the front one. `the topWindow` is another name for it, which OpenXTalk has (WIN-47). The page shows this stack's card as the main view.

## Examples

```xtalk
put the topStack
```

```output
stack "Untitled"
```

## Related

[`openStacks`](openStacks.function.md), [`defaultStack`](defaultStack.property.md)
