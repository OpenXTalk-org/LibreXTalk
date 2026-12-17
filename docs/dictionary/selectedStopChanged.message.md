---
name: selectedStopChanged
type: message
layer: standard library, backend
status: built
synonyms:
rules: GRE-4
compat: OpenXTalk
platforms: all
---

# selectedStopChanged

Sent to a [`gradientRampEditor`](gradientRampEditor.object.md) when the person chooses one of its stops, with its number counted from 1, or 0 when a stop they had chosen is taken away.

## Syntax

```syntax
on selectedStopChanged pIndex
  <statements>
end selectedStopChanged
```

## Description

Only the person's changes send it: setting the property from a script sends nothing, as in OpenXTalk.

## Examples

```xtalk
on selectedStopChanged pIndex
  if pIndex is 0 then exit selectedStopChanged
  put line pIndex of the gradientStops of the target
end selectedStopChanged
```

## Related

[`gradientRampEditor`](gradientRampEditor.object.md)
