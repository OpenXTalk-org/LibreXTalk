---
name: subscribe
type: command
layer: engine
status: built
synonyms:
rules: PUB-1, PUB-2, PUB-4, PUB-5, PUB-6, PUB-7
compat:
platforms: all
---

# subscribe

Asks to be told when something changes, so a palette can keep what it shows up to date without asking again and again.

## Syntax

```syntax
subscribe to <topics> with message <name>
subscribe <object> to <topics> with message <name>
```

## Description

Without an object, the one whose script is running subscribes. `with callback` means the same as `with message`. Several topics are separated by commas. The engine publishes these itself:

- `selection`: which objects are selected.
- `properties`: the properties of the selected objects, or which objects they are.
- `objects`: objects made, deleted, renamed, or put in another order.
- `stacks`: stacks opened, closed, or brought to the front.
- `scripts`: a script was set.
- `tool`: the tool chosen.
- `windows`: a window moved, changed size, was shown, hidden, or minimized, or a stack opened, closed, or came into memory.
- `textSelection`: the text selected in a field, or where the insertion point is. A field's `selectionChanged` then runs even when no handler hears it, so the subscriber is told.

Any other topic is one that scripts publish, with [`publish`](publish.command.md).

The message is sent when the script that made the changes has finished, once, however many changes it made, and before the screen is drawn. Its first parameter lists the topics that changed. For a topic of a script's own, the second is the value it was published with; if it was published several times, only the newest value is sent.

Only a stack that can be seen is told. One that is hidden or minimized is told when it is shown again. When a stack closes, its subscriptions end, so subscribe in its `openStack` handler. What a subscriber changes itself is no news to it.

## Examples

```xtalk
create stack "Brushes"
set the script of this stack to "on showBrush pTopic, pBrush; put pTopic && pBrush; end showBrush"
palette stack "Brushes"
subscribe stack "Brushes" to "brush" with message "showBrush"
publish "brush" with "Round"
publish "brush" with "Square"
```

```output
brush Square
```

## Related

[`publish`](publish.command.md), [`unsubscribe`](unsubscribe.command.md), [`selectedObject`](selectedObject.function.md)
