---
name: lockErrorDialogs
type: property
layer: engine
status: built
synonyms:
rules: LCK-4, LCK-8
compat: LiveCode
platforms: all
---

# lockErrorDialogs

Whether a script's errors go to the object that set this, as an `errorDialog` message. The same as `lock error dialogs` and `unlock error dialogs`.

## Syntax

```syntax
the lockErrorDialogs
set the lockErrorDialogs to true | false
```

## Description

When an error that no `try` catches happens while it is true, the object whose handler set it gets [`errorDialog`](errorDialog.message.md), rather than the object whose script has the error (LCK-8). If nothing handles the message, the error is shown as usual, so it is never lost.

It is false again when the last handler ends (LCK-4), and before the errorDialog handler runs.

## Examples

```xtalk
on errorDialog pError
  put "Something went wrong:" && item 4 of pError
end errorDialog
lock error dialogs
go card "Nowhere"
```

```output
Something went wrong: There is no card "Nowhere"
```

## Related

[`errorDialog`](errorDialog.message.md), [`lock messages`](lock-messages.command.md)
