---
name: xtSnippets
type: property
layer: engine
status: built
synonyms:
rules: IDE-9
compat:
platforms: all
---

# xtSnippets

The snippets the Script Editor offers: short pieces of script, each put in by its name. Setting it sets your own; reading it gives yours and then the standard ones.

## Syntax

```syntax
set the xtSnippets to <snippets>
the xtSnippets
```

## Description

Snippets are plain text:

```text
snippet rep, Repeat with a counter, button field
repeat with ${1:i} = 1 to ${2:10}
  $0
end repeat
end snippet
```

After `snippet` come its name (one word), what it is, and, if it is only for some objects, their kinds; leave the kinds out for every object. `$1`, `$2`, and so on are where Tab goes, `${1:i}` is one that starts with some text, and `$0` is the last. Stops with the same number get the same text. `\$` is a plain dollar sign. A snippet of yours with a standard one's name takes its place.

A mistake is refused, and the error says which line. In the Script Editor, choose **Edit My Snippets...** from the Snippets menu: they are kept for next time.

## Examples

```xtalk
set the xtSnippets to "snippet hi, Say hello" & return & "answer " & quote & "Hello" & quote & return & "end snippet"
put line 1 of the xtSnippets
```

```output
snippet hi, Say hello
```

## Related

[`xtCompleteFor`](xtCompleteFor.property.md)
