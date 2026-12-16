---
name: xtScriptColors
type: property
layer: engine
status: built
synonyms:
rules: IDE-8
compat:
platforms: all
---

# xtScriptColors

The color set scripts are drawn in wherever they are edited: the Script Editor, the Message Box, and any field whose [`xtColorScript`](xtColorScript.property.md) is true.

## Syntax

```syntax
set the xtScriptColors [of <stack>] to <color set>
the xtScriptColors [of <stack>]
```

## Description

A color set is plain text, so you can write your own and pass it on. Each line is a kind of word, its color in light mode, and its color in dark mode:

```text
-- Two dashes start a comment.
name, Ocean
keyword, #005F87, #7FD4FF
comment, gray
variable, none
```

The kinds are `keyword`, `command`, `function`, `property`, `message` (handlers too), `object` (chunks too), `constant`, `variable`, `string`, `number`, and `comment`. A color is a name or `#RRGGBB`; `none` is the field's own text color. One color alone is used in light and dark, and a kind left out has its standard color. A set with a mistake is refused, and the error says which line.

Without a stack it is the global set; when none was set, it gives the standard one, a good start for your own. A stack's own set comes first in that stack; set it to empty to go back to the global one.

In the Script Editor, the **Colors** menu chooses a set, adds one from a file, and saves the one in use. See [`xtUseScriptColors`](xtUseScriptColors.command.md).

## Examples

```xtalk
set the xtScriptColors to "name, Mine" & return & "comment, gray"
put line 2 of the xtScriptColors
```

```output
comment, gray
```

## Related

[`scriptTextFont`](scriptTextFont.property.md), [`stackAppearance`](stackAppearance.property.md)
