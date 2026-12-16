---
name: scrollbarDrag
type: message
layer: object model, backend
status: built
synonyms:
rules: SLD-2, SCL-2
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# scrollbarDrag

Sent to a slider as the person moves it, with its new value, and to a field as its text is scrolled.

## Syntax

```syntax
on scrollbarDrag [<value>]
```

## Description

It is sent while the slider moves, not only when it is let go. While the handler runs, only the newest value waits, so a fast drag doesn't pile up messages. The slider's `thumbPosition` is already the new value.

## Examples

```xtalk
create scrollbar "Volume"
set the script of scrollbar "Volume" to "on scrollbarDrag pValue; put pValue; end scrollbarDrag"
send "scrollbarDrag 40" to scrollbar "Volume"
```

```output
40
```

## Related

[`scrollbar`](scrollbar.object.md), [`thumbPosition`](thumbPosition.property.md)
