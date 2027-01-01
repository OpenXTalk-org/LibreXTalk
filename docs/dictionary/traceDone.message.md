---
name: traceDone
type: message
layer: standard library
category: ide
status: built
synonyms:
rules: DBG-15
compat: MetaCard
platforms: all
---

# traceDone

Says that a script that was paused has ended.

## Syntax

```syntax
on traceDone
```

## Description

Sent once to the debugger's own stack, when the script has run to its end, was stopped, or failed. The standard library's handler closes the Debugger palette and takes the arrow out of the Script Editor.

## Examples

```xtalk norun
on traceDone
  put "Nothing is paused" into field "Where"
end traceDone
```

## Related

[`traceBreak`](traceBreak.message.md)
