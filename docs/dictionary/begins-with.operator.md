---
name: begins with
type: operator
layer: core syntax, engine
status: built
synonyms: ends with
rules: OPR-2
compat: LiveCode
platforms: all
---

# begins with

True when text starts (or, with `ends with`, ends) with other text, ignoring case unless `the caseSensitive` is true.

## Syntax

```syntax
<text> begins with <text>
<text> ends with <text>
```

## Examples

```xtalk
put "notes.txt" ends with ".TXT"
put "rgb(1,2,3)" begins with "hsl("
```

```output
true
false
```
