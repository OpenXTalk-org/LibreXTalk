---
name: revCacheGeometry
type: command
layer: standard library
status: built
synonyms:
rules: GEO-1, GEO-2, GEO-3, GEO-4
compat: LiveCode
platforms: all
---

# revCacheGeometry

Keeps the controls where they are now: their geometry settings are worked out again from their present places.

## Syntax

```syntax
revCacheGeometry
```

## Description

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
revCacheGeometry
revUpdateGeometry
put item 1 of the loc of button "Close"
```

```output
100
```

## Related

[`revUpdateGeometry`](revUpdateGeometry.command.md)
