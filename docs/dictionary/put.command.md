---
name: put
type: command
layer: core syntax, engine
status: built
synonyms:
rules: CHK-4, ARR-2
compat: HyperCard, LiveCode, OpenXTalk
platforms: all
---

# put

Shows a value, or puts it into a container: a variable, a field, a chunk, an array element, or a menu.

## Syntax

```syntax
put <expression>
put <expression> into | before | after <container>
```

## Description

With no container, `put` shows the value: in the message box, the terminal, or the page. `into` replaces the container's contents; `before` and `after` add to them. Containers are variables, fields, chunks of either (`word 2 of x`), and array elements (`a["k"]`). A variable never assigned evaluates to its own name, as in classic HyperTalk.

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
