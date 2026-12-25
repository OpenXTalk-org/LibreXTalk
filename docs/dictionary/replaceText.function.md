---
name: replaceText
type: function
layer: engine
status: built
synonyms:
rules: REX-1, REX-3
compat: LiveCode, OpenXTalk
platforms: all
---

# replaceText

A text with every match for a regular expression replaced.

## Syntax

```syntax
replaceText(<text>, <pattern>, <replacement>)
```

## Description

The replacement goes in as it stands: `\1` and `&` have no special meaning, as in OpenXTalk. A pattern that matches nothing at all, as `x*` can, ends the search.

Matching always tells capitals from small letters; start the pattern with `(?i)` to ignore the difference. The patterns are those of [`matchText`](matchText.function.md). For plain text, `replace` is simpler and faster.

## Examples

```xtalk
put replaceText("colour or color", "colou?r", "hue")
put replaceText("a1b22c", "\d+", "-")
```

```output
hue or hue
a-b-c
```

## Related

[`replace`](replace.command.md), [`matchText`](matchText.function.md)
