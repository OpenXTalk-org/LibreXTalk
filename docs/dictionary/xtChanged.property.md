---
name: xtChanged
type: property
layer: object model
status: built
synonyms:
rules: IDE-4
compat:
platforms: all
---

# xtChanged

Whether a stack has changes that aren't saved. Applies to: stacks. Read-only.

## Syntax

```syntax
the xtChanged of <stack>
```

## Description

True when the stack's mainstack would save differently from when it was last opened, saved, or made: a property set, an object made or deleted, a script changed, in it or in any of its substacks. Where its window is and which card it shows don't count, as they change while a stack is used, not made. A new stack that hasn't been touched is false.

The IDE reads it to warn before quitting with stacks not saved (IDE-4, [`xtConfirmQuit`](xtConfirmQuit.command.md)); a script may read it to save only what changed. It can't be set: save the stack to make it false. The `xt` in its name marks it as libreXTalk's own.

## Examples

```xtalk
create stack "Notes"
put the xtChanged of stack "Notes" into tNew
create card
put tNew && the xtChanged of stack "Notes"
```

```output
false true
```

## Related

[`save`](save.command.md), [`xtConfirmQuit`](xtConfirmQuit.command.md)
