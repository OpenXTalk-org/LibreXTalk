---
name: loudness
type: property
layer: object model
status: built
synonyms:
rules:
compat: HyperCard, LiveCode
platforms: all
---

# loudness

An audio clip's volume, 0 to 100. Applies to: audioClips.

## Syntax

```syntax
the loudness of <object>
set the loudness of <object> to <value>
```

## Examples

```xtalk
create audioClip "A"
put the loudness of audioClip "A"
```

```output
100
```
