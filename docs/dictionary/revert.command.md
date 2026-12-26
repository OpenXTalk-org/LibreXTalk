---
name: revert
type: command
layer: object model
status: built
synonyms: 
rules: RVT-1
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# revert

Goes back to a stack as it was last saved, with its substacks: every change since is lost.

## Syntax

```syntax
revert
revert <stack>
```

## Description

Without a stack, it is this stack. The stack's file is read, the stack closes (it gets `closeStack`), and the one from the file opens in its place at its first card, with its opening messages. A stack that isn't open is replaced and stays closed.

A script of the stack that is reverted goes on to its end, but its `me` is gone with the old stack.

The file is read before anything is changed. If it can't be, or the stack was never saved, the stack stays as it is and `the result` says why. (OXT-Beyond throws a stack that was never saved away.)

## Examples

```xtalk
revert
put the result
```

```output
The stack has never been saved
```

## Related

[`save`](save.command.md)
