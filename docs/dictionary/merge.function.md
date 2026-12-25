---
name: merge
type: function
layer: engine
status: built
synonyms:
rules: MRG-1
compat: LiveCode, OpenXTalk
platforms: all
---

# merge

A text with the expressions and scripts in it replaced by their values.

## Syntax

```syntax
merge(<text>)
```

## Description

`[[expression]]` becomes the expression's value. `<?statements?>` runs the statements, and becomes what they `return`, or nothing. Both use the variables of the handler that called `merge`, and can change them.

What can't be understood, or stops with an error, is left as it was written. Since it runs what is in the text, don't merge text from someone you don't trust.

## Examples

```xtalk
put "Ada" into tName
put merge("Hello, [[tName]]! 6 x 7 is [[6*7]].")
put merge("Today: <?if 2 > 1 then return "&quote&"yes"&quote&"?>")
```

```output
Hello, Ada! 6 x 7 is 42.
Today: yes
```

## Related

[`value`](value.function.md), [`do`](do.command.md), [`format`](format.function.md)
