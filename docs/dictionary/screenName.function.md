---
name: screenName
type: function
layer: host
status: built
synonyms: screenVendor
rules: SCN-1
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# screenName

The display's name, and with `screenVendor`, who made the windowing system.

## Syntax

```syntax
the screenName
the screenVendor
```

## Description

On a Mac they are `local Mac` and `Mac OS`. On Linux and other X11 systems `the screenName` is the DISPLAY, such as `:0`, to pass to a program started with `open process` so it appears on the same screen. Elsewhere, or with no screen, they are empty.

## Examples

```xtalk
put the screenName
```

## Related

[`screenDepth`](screenDepth.function.md)
