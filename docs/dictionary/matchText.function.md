---
name: matchText
type: function
layer: engine
status: built
synonyms:
rules: REX-1, REX-2
compat: LiveCode, OpenXTalk
platforms: all
---

# matchText

Whether a text has a match for a regular expression, and what its groups matched.

## Syntax

```syntax
matchText(<text>, <pattern> [, <variable> ...])
```

## Description

A regular expression is a pattern for text:

| Written | Matches |
|---|---|
| `.` | any character but a line break |
| `[abc]`, `[a-z]`, `[^a-z]` | one of these, one in the range, one not in it |
| `\d`, `\w`, `\s` | a digit, a letter or digit or `_`, a space of any kind; `\D`, `\W`, `\S` the opposite |
| `*`, `+`, `?`, `{2,5}` | the piece before it any number of times, at least once, at most once, 2 to 5 times; a `?` after makes it as few as can be, a `+` never gives any back |
| `^`, `$`, `\b` | the start, the end (or before a last line break), the edge of a word |
| `(...)`, `(?:...)`, `(?<name>...)` | a group that remembers what it matched, one that doesn't, one with a name |
| `a\|b`, `\1` | one or the other; what group 1 matched |
| `(?=...)`, `(?!...)`, `(?<=...)`, `(?<!...)` | something comes next, doesn't, came before, didn't |
| `(?i)`, `(?m)`, `(?s)`, `(?x)` | from here: ignore case; `^` and `$` at every line; `.` matches line breaks; spaces and `#` comments don't count |
| `\.` | the sign itself; also `\t`, `\n`, `\x41`, `\Q...\E` |

The first variable gets what the first group (the first pair of parentheses) matched, the second what the second did. A group that took no part, or a variable with no group, gets empty. With no match the variables keep their values.

Matching always tells capitals from small letters; start the pattern with `(?i)` to ignore the difference. A pattern that can't be read, or one that would take too long, is an error that says why.

## Examples

```xtalk
put matchText("Order 1024 is late", "\d+")
if matchText("Ada Lovelace", "(\w+) (\w+)", tFirst, tLast) then put tLast & comma && tFirst
put matchText("HELLO", "(?i)hello")
```

```output
true
Lovelace, Ada
true
```

## Related

[`matchChunk`](matchChunk.function.md), [`replaceText`](replaceText.function.md), [`filter`](filter.command.md), [`contains`](contains.operator.md)
