---
name: dragData
type: property
layer: engine, backend
status: partial
synonyms: acceptDrop, dragAction, dragSource, dragDestination, dragEnter, dragMove, dragLeave, dragDrop
rules: DRG-1, DRG-2
compat: LiveCode (names as remembered; to check against OXT's documentation)
platforms: all
---

# dragData

What a drag carries, by type: `the dragData["text"]`, `the dragData["files"]` (one file per line), `the dragData["html"]`. It can be read whole (an array) or by key, and set by a script.

## Syntax

```syntax
the dragData["text" | "files" | "html" | ...]
set the dragData["text"] to <value>
set the acceptDrop to true | false
the dragAction, the dragSource, the dragDestination
```

## Description

When something is dragged over a card or part, it gets `dragEnter`, then `dragMove` while the pointer moves, and `dragLeave` when it leaves. A `dragEnter` handler that sets `the acceptDrop` to true accepts the drop; a field accepts dropped text on its own. On the drop, the object gets `dragDrop`, and `the dragData` holds what was dropped. `the dragAction` is `copy` (the default), `move`, `link`, or `none`.

In a web page, files and text can be dropped from the desktop or another program. Dropped files count as files the person chose, so `url "file:" & line 1 of the dragData["files"]` reads them at any user level. During the drag a browser shows a page only what kinds of data are coming, so `the dragData` has empty values in `dragEnter` and its contents at `dragDrop`.

Not yet: drags that start inside the stack (`dragStart`, `dragEnd`, `the dragSource` from a control), and native backends.

## Examples

```xtalk
set the dragData["text"] to "hello"
put the dragData["text"]
set the dragAction to "move"
put the dragAction
```

```output
hello
move
```

```xtalk norun
on dragEnter
  set the acceptDrop to true
end dragEnter
on dragDrop
  put url ("file:" & line 1 of the dragData["files"]) into field "Text"
end dragDrop
```
