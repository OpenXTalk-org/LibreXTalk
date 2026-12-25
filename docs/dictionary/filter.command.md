---
name: filter
type: command
layer: engine
status: built
synonyms:
rules: FLT-1, FLT-2, FLT-3, FLT-4, REX-4
compat: LiveCode, OpenXTalk
platforms: all
---

# filter

Keeps only the lines or items of a text, or the keys or elements of an array, that match a pattern or pass a test.

## Syntax

```syntax
filter [lines | items | keys | elements of] <source> with|matching [wildcard [pattern]] <pattern> [into <container>]
filter [lines | items | keys | elements of] <source> without|not matching [wildcard [pattern]] <pattern> [into <container>]
filter [lines | items | keys | elements of] <source> with|without|matching|not matching regex [pattern] <pattern> [into <container>]
filter [lines | items | keys | elements of] <source> where <test> [into <container>]
```

## Description

In a pattern, `*` matches any run of characters, `?` any one character, and `[abc]` any one of those characters (`[a-z]` a range, `[!a]` anything but those). Every other character matches itself. Case is ignored unless `the caseSensitive` is true. The pattern must match the whole line or item (FLT-1).

Lines are the default; items use `the itemDelimiter`. `keys of` and `elements of` go through an array, and leave the elements whose key, or whose value, matches (FLT-2).

With `where`, each piece in turn is in the variable `each`, and stays when the test is true (FLT-3). The test can call functions, and those can wait. A test that gives neither true nor false is an error.

With `into`, the result goes into that container and the original is left as it was. Without it, a container is changed itself, and the result for anything else, such as a property or text in quotes or parentheses, goes into [`it`](it.keyword.md) (FLT-4).

A delimiter at the very end has an empty piece after it, tested like the others, so it stays only when that one does: `filter items of tList with "*"` leaves `a,b,` as it is.

With `regex`, the pattern is a regular expression, written as for [`matchText`](matchText.function.md), and a line or item is kept when any part of it matches. Case is ignored here too unless the caseSensitive is true (REX-4).

`filter` is a command only when a source and `with`, `without`, `matching`, `not matching`, or `where` follow it, so a handler named `filter` still works.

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
filter items of "3,12,7,20" where each > 5
put it
filter keys of {"red": 1, "green": 2} with "r*" into tColors
put the keys of tColors
```

```output
apple
avocado
coat
Ann,Al
12,7,20
red
```

## Related

[`replace`](replace.command.md), [`sort`](sort.command.md)
