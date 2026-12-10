---
name: screenGamma
type: property
layer: engine
status: partial
synonyms: screenNoPixmaps, screenSharedMemory
rules: SET-5, SCN-2
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# screenGamma

Settings for how the screen is drawn, from older engines: `the screenGamma`, the gamma for PNG images (2.2); `the screenNoPixmaps`, drawing straight into windows instead of off screen first (false); `the screenSharedMemory` (false).

## Syntax

```syntax
set the screenGamma to <number>
set the screenNoPixmaps to {true | false}
set the screenSharedMemory to {true | false}
```

## Description

libreXTalk remembers them, so scripts that set them run, but the backend decides how it draws.

## Examples

```xtalk
put the screenGamma
set the screenGamma to 1.8
put the screenGamma
```

```output
2.2
1.8
```

## Related

[`screenDepth`](screenDepth.function.md)
