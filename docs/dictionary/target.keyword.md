---
name: target
type: keyword
layer: object model
status: built
synonyms:
rules:
compat: HyperCard, LiveCode
platforms: all
---

# target

The object a message was first sent to.

## Syntax

```syntax
the target
```

## Description

In a handler further along the message path, `me` is the handler's object and `the target` is where the message started.

## Examples

```xtalk
set the script of this card to "on mouseUp; put the short name of the target; end mouseUp"
create button "Go"
send mouseUp to button "Go"
```

```output
Go
```

## Related

[`me`](me.keyword.md)
