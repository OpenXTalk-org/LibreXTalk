---
name: lock clipboard
type: command
layer: engine, host
status: built
synonyms:
rules: CPY-6, LCK-2
compat: LiveCode
platforms: all
---

# lock clipboard

Keeps the clipboard as it is while a script works with it.

## Syntax

```syntax
lock [the] clipboard
unlock [the] clipboard
```

## Description

Until it is unlocked, what other programs copy isn't seen, and what the script puts there isn't given to them (CPY-6). It is unlocked when the script ends. `the rawClipboardData` needs it.

## Examples

```xtalk
lock the clipboard
set the clipboardData["text"] to "a"
put the lockClipboard
unlock the clipboard
put the lockClipboard
```

```output
true
false
```

## Related

[`rawClipboardData`](rawClipboardData.property.md), [`clipboardData`](clipboardData.property.md)
