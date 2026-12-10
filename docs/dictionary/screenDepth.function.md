---
name: screenDepth
type: function
layer: engine, host
status: built
synonyms: screenColors, screenType
rules: SCN-1
compat: HyperCard, MetaCard, LiveCode, OpenXTalk
platforms: all
---

# screenDepth

How many bits each pixel of the main screen has, with `screenColors` how many colors that makes, and with `screenType` what kind of color it is.

## Syntax

```syntax
the screenDepth
the screenColors
the screenType
screenDepth()
```

## Description

Today's screens give 32, and `the screenColors` is then 2 to the 32nd power. `the screenType` is `DirectColor` above 16 bits, `TrueColor` up to 16, `PseudoColor` up to 8, and `StaticGray` for a black and white screen. With no screen they are 0, 1 and empty.

## Examples

```xtalk
if the screenDepth > 8 then put "many colors" else put "few colors"
```

## Related

[`screenRect`](screenRect.function.md), [`screenName`](screenName.function.md)
