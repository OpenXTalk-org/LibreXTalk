---
name: urlSetStatusCallback
type: command
layer: engine, host
status: built
synonyms: libURLSetStatusCallback
rules: URL-20
compat: LiveCode, OpenXTalk
platforms: all
---

# urlSetStatusCallback

Sends a message whenever a web address in the background gets further.

## Syntax

```syntax
urlSetStatusCallback [<message> [, <object>]]
```

## Description

The message gets the address and its [`URLStatus`](URLStatus.function.md), such as `loading,2048,10000`, for a progress bar. It goes to the object, or to the current card, where a library can handle it. There is one such message at a time; without parameters there is none.

A script that waits for `url` itself gets no such messages.

## Examples

```xtalk norun
urlSetStatusCallback "progress", the long id of me

on progress pAddress, pStatus
  put item 2 of pStatus into field "So Far"
end progress
```

## Related

[`load`](load.command.md), [`URLStatus`](URLStatus.function.md)
