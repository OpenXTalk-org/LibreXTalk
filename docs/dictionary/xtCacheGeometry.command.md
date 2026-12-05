---
name: xtCacheGeometry
type: command
layer: standard library
status: built
synonyms: revCacheGeometry
rules: GEO-1, GEO-2, GEO-3, GEO-4, LCN-1
compat: LiveCode
platforms: all
---

# xtCacheGeometry

Keeps the controls where they are now: their geometry settings are worked out again from their present places.

## Syntax

```syntax
xtCacheGeometry
revCacheGeometry
```

## Description

`revCacheGeometry`, as scripts written for LiveCode call it, does the same: the engine sends it here.

Use it after a script moves a control that has geometry settings, or the control goes back when the window is next resized.

## Examples

```xtalk
create button "Close"
put true into g["Master"]
put true into g["Master,moveH"]
put true into g["Master,moveHAbsolute"]
put "card" into g["Master,moveHObjectRef"]
put "Right" into g["Master,moveHObjectSide"]
put -60 into g["Master,moveHDistance"]
set the cREVGeometry of button "Close" to g
set the loc of button "Close" to 100,100
xtCacheGeometry
xtUpdateGeometry
put item 1 of the loc of button "Close"
```

```output
100
```

## Related

[`xtUpdateGeometry`](xtUpdateGeometry.command.md)
