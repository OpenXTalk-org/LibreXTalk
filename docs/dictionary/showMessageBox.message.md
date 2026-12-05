---
name: showMessageBox
type: message
layer: standard library
status: built
synonyms: hideMessageBox, messageBoxShowValue, messageBoxMake
rules: MSG-3
compat:
platforms: all
---

# showMessageBox

The standard library's handlers for the message box, a palette stack of its own named "Message Box" (MSG-3).

## Syntax

```syntax
showMessageBox [<location>]
hideMessageBox
messageBoxShowValue
messageBoxMake
```

## Description

`show msg [at <location>]` sends `showMessageBox`, and `hide msg` sends `hideMessageBox`. Where windows are shown (the page, the desktop app), every `put` without a container also sends `messageBoxShowValue`, which puts the value in the stack's Results field, replacing what was there, and shows the stack, as HyperCard's message box did. `messageBoxMake` makes the stack the first time it's needed, without changing the current stack, and with messages locked meanwhile.

The stack has a one-line Command field: Return there runs its line with `do` in the stack in front, not in the message box. Return in any other field goes on as usual.

The messages go through the current card's message path, so a stack can handle them to change how its message box works. Where no windows are shown, as in `xt`, `put` goes to the terminal and no stack is made unless a script shows it.

## Examples

```xtalk
show msg at 200,150
put the mode of stack "Message Box"
hide msg
```

```output
palette
```

## Related

[`msg`](msg.keyword.md), [`put`](put.command.md)
