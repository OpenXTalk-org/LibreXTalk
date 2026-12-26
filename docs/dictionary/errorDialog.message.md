---
name: errorDialog
type: message
layer: engine
status: built
synonyms:
rules: LCK-8
compat: LiveCode
platforms: all
---

# errorDialog

Sent when a script stops at an error that no `try` caught.

## Syntax

```syntax
on errorDialog pError
```

## Description

It goes to the object whose script has the error, or, while [`the lockErrorDialogs`](lockErrorDialogs.property.md) is true, to the object whose handler set that (LCK-8), and up the message path from there. When something handles it, the error isn't shown any other way; when nothing does, it is shown as usual. The handlers that were running have stopped by then.

The parameter is what a script gave `throw`, or else a line of four items: an error code, which is always 0 here, the line of the script, the column, always 0, and what went wrong. What went wrong may have commas of its own: use `item 4 to -1`.

An error in the errorDialog handler itself is shown as usual. So is one in a statement typed at the prompt, unless error dialogs are locked.

## Examples

```xtalk
create button "Go"
set the script of button "Go" to "on run" & return & "go card 99" & return & "end run"
set the script of this card to "on errorDialog pError; put pError; end errorDialog"
send "run" to button "Go"
```

```output
0,2,0,There is no card 99
```

## Related

[`lockErrorDialogs`](lockErrorDialogs.property.md), [`throw`](throw.command.md)
