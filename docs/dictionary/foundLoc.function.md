---
name: foundLoc
type: function
layer: engine, backend
status: built
synonyms:
rules: SEL-21
compat: LiveCode, OpenXTalk
platforms: all
---

# foundLoc

Where the text the last `find` found begins, as `x,y` on the card: the top left of its first character.

## Syntax

```syntax
the foundLoc
foundLoc()
```

## Description

Empty if nothing was found.

## Examples

```xtalk
create field "F"
set the rect of field "F" to 20,30,220,130
put "one two" into field "F"
find "two"
put the foundLoc is within the rect of field "F"
```

```output
true
```

## Related

[`foundText`](foundText.function.md), [`find`](find.command.md)
