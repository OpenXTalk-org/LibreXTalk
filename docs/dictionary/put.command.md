---
name: put
type: command
layer: core syntax, engine
status: built
synonyms:
rules: MSG-2, CHK-4, ARR-2, SEL-6, IMG-22
compat: HyperCard, LiveCode, OpenXTalk
platforms: all
---

# put

Shows a value, or puts it into a container: a variable, a field, a chunk, an array element, or a menu.

## Syntax

```syntax
put <expression>
put <expression> into | before | after <container>
put <expression> into | before | after the selection
```

## Description

With no container, `put` shows the value: in the message box, the terminal, or the page, and the message box ([`msg`](msg.keyword.md)) then holds it; `put x into msg` does the same (MSG-1, MSG-2). `into` replaces the container's contents; `before` and `after` add to them. Containers are variables, fields, chunks of either (`word 2 of x`), and array elements (`a["k"]`). A variable never assigned evaluates to its own name, as in classic HyperTalk; after a line that would assign it, such as one in an `if` that didn't run, it is empty (VAL-20).

`the selection` (also `the selectedText` or `the selectedChunk`) is the selected text of a field: `into` replaces it, and `before` or `after` adds to it. The insertion point then follows the new text, as when typing. With nothing selected, nothing happens (SEL-6).

`put <picture> into image ...` keeps the bytes as the image's picture, as setting its `text` does, so `put url ("binfile:" & tPath) into image "Logo"` shows a picture file; `before` and `after` an image are errors (IMG-22).

## Examples

```xtalk
put 2 + 3
put "world" into x
put "hello " before x
put "!" after x
put x
```

```output
5
hello world!
```

```xtalk
put "a b c" into t
put "B" into word 2 of t
put t
```

```output
a B c
```

## Related

[`get`](get.command.md), [`it`](it.keyword.md), [`delete`](delete.command.md)
