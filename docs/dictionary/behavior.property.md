---
name: behavior
type: property
layer: object model
status: built
synonyms: parentScript
rules: BHV-1, BHV-2, BHV-3, BHV-4, BHV-5
compat: LiveCode
platforms: all
---

# behavior

Another object, a button or a stack, whose script acts as this object's own: one script shared by many objects.

## Syntax

```syntax
the behavior of <object>
set the behavior of <object> to <reference to a button or stack>
set the behavior of <object> to empty
```

## Description

A message an object gets goes first to its own script, then to its behavior's script, then to that behavior's own behavior, and so on, and only then on to the object's owner: its group, card, and stack (BHV-2). OpenXTalk's dictionary gives the same order.

In a behavior's handler, `me` is the object that got the message, not the button or stack holding the script, so `the short name of me` and `the owner of me` are the object's (BHV-3). Its private handlers can be called from its other handlers as usual. Each object that uses a behavior has its own script local variables, starting from the values the behavior's script declares (BHV-4).

Set it to a reference to the object, as `the long id of button "Shared"`: written plainly, `button "Shared"` would give the button's contents, not the button. It reads back as the behavior's long id, and empty takes the behavior away. Anything other than a button or a stack is an error, and so is a behavior that would lead back to the object itself (BHV-1).

A script-only stack that says `with behavior "Name"` on its first line keeps it. A binary OpenXTalk or LiveCode stack's behaviors aren't read yet: the import notes say so (BHV-5).

`parentScript` is OpenXTalk's older name for it.

## Examples

```xtalk
create button "Shared"
set the script of button "Shared" to "on mouseUp" & return & "put the short name of me" & return & "end mouseUp"
create button "One"
create button "Two"
set the behavior of button "One" to the long id of button "Shared"
set the behavior of button "Two" to the long id of button "Shared"
send "mouseUp" to button "One"
send "mouseUp" to button "Two"
```

```output
One
Two
```

## Related

[`me`](me.keyword.md), [`pass`](pass.command.md), [`start using`](start-using.command.md)
