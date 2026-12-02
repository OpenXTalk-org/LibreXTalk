---
name: multi-line text
type: keyword
layer: core syntax
status: built
synonyms: """
rules: LEX-14
compat: libreXTalk
platforms: all
---

# multi-line text

Text over several lines, written as it is, quotes and comments included. Most useful for giving an object a whole script.

## Syntax

```syntax
"""
<lines of text>
"""
```

## Description

`"""` at the end of a line opens the text, and it runs to the next line that starts with `"""`. The closing line's indentation comes off every line, so the text can be indented with the script around it. The rest of the closing line continues the statement, as in `""" into tText`.

Everything in between is kept as written: double quotes, `--` and `#`, `¬`, and blank lines. No line of the text can start with `"""`. Text left open makes the prompt ask for more lines, and anything after an opening `"""` on its line is an error.

A stack whose handlers are set this way keeps them when it is saved, so they work in a standalone built from it.

## Examples

```xtalk
create button "Greet"
set the script of button "Greet" to """
  on mouseUp
    put "Hello," && the short name of me
  end mouseUp
  """
send "mouseUp" to button "Greet"
put """
  one "quoted" -- not a comment
  two
  """ into tText
put the number of lines of tText
put line 1 of tText
```

```output
Hello, Greet
2
one "quoted" -- not a comment
```

## Related

[`comments`](comments.keyword.md), [`the`](the.keyword.md)
