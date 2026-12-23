---
name: token
type: chunk
layer: engine
status: built
synonyms: tokens
rules: CHK-17
compat: LiveCode
platforms: all
---

# token

A word or symbol of a script.

## Syntax

```syntax
token <n> of <text>
token <n> to <m> of <text>
the number of tokens in <text>
```

## Description

Symbols such as `(` and `+` are tokens of their own, quoted text is one without its quotes, and comments are left out. Deleting a token removes it alone and leaves the spaces around it, as OpenXTalk does: `delete token 1 of "put x"` leaves ` x`.

## Examples

```xtalk
put token 2 of "someFunction(a+b)"
put the number of tokens in "a+b"
```

```output
(
3
```

## Related

[`word`](word.chunk.md), [`tokenOffset`](tokenOffset.function.md)
