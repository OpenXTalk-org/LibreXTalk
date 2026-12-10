---
name: startup
type: message
layer: object model, backend
status: built
synonyms:
rules: STU-1
compat: HyperCard, MetaCard, LiveCode, OpenXTalk
platforms: all
---

# startup

Sent once, when the program starts, to the card its first stack opens on, before `preOpenStack`. Use it to set things up: load libraries with `start using`, open other stacks, declare globals.

## Syntax

```syntax
on startup
  <statements>
end startup
```

## Description

A standalone's stack gets it when the standalone starts, and so does a stack run from the command line with `xt run stack.xtstack.html` (or any stack file `xt` opens, such as a MetaCard or LiveCode stack). Stacks opened later, while the program runs, never get it, and neither does a stack opened in the test page.

## Examples

```xtalk
on startup
  start using stack "Library"
  global gStarted
  put the seconds into gStarted
end startup
```

## Related

[`preOpenStack`](preOpenStack.message.md), [`openStack`](openStack.message.md)
