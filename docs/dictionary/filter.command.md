---
name: filter
type: command
layer: engine
status: built
synonyms:
rules: FLT-1, REX-4
compat: LiveCode
platforms: all
---

# filter

Keeps only the lines (or items) of a container that match a pattern, or only those that don't.

## Syntax

```syntax
filter [lines of | items of] <container> with|matching [wildcard [pattern]] <pattern> [into <container>]
filter [lines of | items of] <container> without|not matching [wildcard [pattern]] <pattern> [into <container>]
filter [lines of | items of] <container> with|without|matching|not matching regex [pattern] <pattern> [into <container>]
```

## Description

In a pattern, `*` matches any run of characters, `?` any one character, and `[abc]` any one of those characters (`[a-z]` a range, `[!a]` anything but those). Every other character matches itself. Case is ignored unless `the caseSensitive` is true. The pattern must match the whole line or item (FLT-1).

With `into`, the result goes into that container and the original is left as it was. Items use `the itemDelimiter`.

With `regex`, the pattern is a regular expression, written as for [`matchText`](matchText.function.md), and a line or item is kept when any part of it matches. Case is ignored here too unless the caseSensitive is true (REX-4).

`filter` is a command only when a container and `with`, `without`, `matching`, or `not matching` follow it, so a handler named `filter` still works.

## Examples

```xtalk
put "apple" & return & "Banana" & return & "avocado" into tFruit
filter tFruit with "a*"
put tFruit
put "cat,cut,coat" into tWords
filter items of tWords without "c?t" into tLong
put tLong
put "Ann,Bob,Al" into tNames
filter items of tNames matching regex "^a"
put tNames
```

```output
apple
avocado
coat
Ann,Al
```

## Related

[`replace`](replace.command.md), [`sort`](sort.command.md)
