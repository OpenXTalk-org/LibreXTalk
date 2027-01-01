---
name: hidePalettes
type: property
layer: engine, backend
status: built
synonyms:
rules: WIN-57
compat: MetaCard, LiveCode, OpenXTalk
platforms: web, native
---

# hidePalettes

Whether palettes are hidden while another program is in front.

## Syntax

```syntax
the hidePalettes
set the hidePalettes to {true | false}
```

## Description

False at first. Palettes come back when this program does. Until a script sets it, a native Mac app hides its palettes, as Mac programs do; setting it to false keeps them in sight, over other programs' windows.

## Examples

```xtalk
set the hidePalettes to true
put the hidePalettes
```

```output
true
```

## Related

[`palette`](palette.command.md), [`hideBackdrop`](backdrop.property.md)
