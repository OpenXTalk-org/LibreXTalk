---
name: copy
type: command
layer: object model
status: built
synonyms:
rules: CPY-2, CPY-3, CPY-7
compat: LiveCode
platforms: all
---

# copy

Copies an object to the clipboard, or to another place.

## Syntax

```syntax
copy
copy <object>
copy <control> to <card or group>
copy <card> to <stack>
```

## Description

Without an object, it copies what is selected. With a place, the clipboard stays as it was, and `it` is the new object. A card copied to another stack takes its backgrounds along. With no object selected, the text selected in a field is copied (CPY-7). Other programs don't see the objects.

## Examples

```xtalk
create button "A"
create card "Two"
copy button "A" of card 1 to card "Two"
put the number of buttons of card "Two"
```

```output
1
```

## Related

[`cut`](cut.command.md), [`paste`](paste.command.md), [`clone`](clone.command.md)
