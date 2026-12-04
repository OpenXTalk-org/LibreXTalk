---
name: copy
type: command
layer: object model
status: built
synonyms:
rules: CPY-2, CPY-3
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

Without an object, it copies what is selected. With a place, the clipboard stays as it was, and `it` is the new object. A card copied to another stack takes its backgrounds along. Text can't be copied this way yet, and other programs don't see the objects.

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
