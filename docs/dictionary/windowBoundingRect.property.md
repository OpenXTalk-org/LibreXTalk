---
name: windowBoundingRect
type: property
layer: engine, host
status: built
synonyms:
rules: WIN-34
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# windowBoundingRect

The rectangle windows are placed in: the main screen's working area, without the system's menu bar and Dock or task bar, unless a script set another.

## Syntax

```syntax
the windowBoundingRect
set the windowBoundingRect to <rect>
```

## Description

Scripts use it to put a window where it can be seen: MetaCard's IDE puts its Message Box 50 pixels above its bottom. A script can set it, for its own scripts to read, or set it to empty to go back to the screen's working area; anything but four numbers is an error. libreXTalk doesn't yet keep windows inside a rectangle a script set.

With no screen, as under `xt run`, it is empty until a script sets it.

## Examples

```xtalk
set the windowBoundingRect to "0,40,800,560"
put item 4 of the windowBoundingRect - 50
set the windowBoundingRect to empty
```

```output
510
```

## Related

[`screenRect`](screenRect.function.md)
