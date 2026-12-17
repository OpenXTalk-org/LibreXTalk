---
name: gradientStopsChanged
type: message
layer: standard library, backend
status: built
synonyms:
rules: GRE-4
compat: OpenXTalk
platforms: all
---

# gradientStopsChanged

Sent to a [`gradientRampEditor`](gradientRampEditor.object.md) when the person changes its stops with the mouse: added, moved, or taken away. Its `gradientStops` are already the new ones.

## Syntax

```syntax
on gradientStopsChanged
  <statements>
end gradientStopsChanged
```

## Description

Only the person's changes send it: setting the property from a script sends nothing, as in OpenXTalk.

## Examples

```xtalk
on gradientStopsChanged
  set the fillGradient["ramp"] of graphic 1 to the gradientStops of the target
end gradientStopsChanged
```

## Related

[`gradientRampEditor`](gradientRampEditor.object.md)
