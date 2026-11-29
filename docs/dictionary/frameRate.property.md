---
name: frameRate
type: property
layer: object model
status: built
synonyms:
rules:
compat: HyperCard, LiveCode
platforms: all
---

# frameRate

A video clip's frames per second (0: its own). Applies to: videoClips.

## Syntax

```syntax
the frameRate of <object>
set the frameRate of <object> to <value>
```

## Examples

```xtalk
create videoClip "V"
put the frameRate of videoClip "V"
```

```output
0
```
