---
name: addColor
type: command
layer: standard library
status: built
rules: MHC-24, MHC-22
compat: HyperCard
platforms: all
---

# addColor

A stand-in for HyperCard's AddColor external, so a stack colored with HyperCard 2's Color Tools keeps running. It does nothing: the colors come in with the stack and are always shown.

## Syntax

```syntax
addColor <what> [, <effect> [, <duration> [, <key>]]]
```

## Description

HyperCard 2's Color Tools stored a stack's colors in its resources and painted them with an external command, AddColor, that the stack's scripts called on each card (`addColor colorCard`), to set itself up (`addColor install`), and to stop (`addColor remove`). When a HyperCard stack is imported, its colors become colored rectangles and pictures drawn with the `blendMultiply` [`ink`](ink.property.md), so they are there from the start (MHC-22), and this stand-in has nothing to do. The visual effect AddColor could play with `colorCard` isn't played.

A stack that has its own `addColor` handler keeps it: the stand-in is in the standard library, after the stack on the message path.

## Examples

```xtalk
addColor install, 8
addColor colorCard, barnDoorOpen, 45
put "colored"
```

```output
colored
```

## Related

[`ink`](ink.property.md)
