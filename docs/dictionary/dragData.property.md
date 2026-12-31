---
name: dragData
type: property
layer: engine, backend
status: built
synonyms: acceptDrop, dragAction, dragSource, dragDestination, dragStart, dragEnter, dragMove, dragLeave, dragDrop, dragEnd, allowableDragActions, dragImage, dragImageOffset, dragDelta, dropChunk
rules: DRG-1 to DRG-11
compat: LiveCode, OpenXTalk
platforms: all
---

# dragData

What a drag carries, by type: `the dragData["text"]`, `the dragData["files"]` (one file per line), `the dragData["html"]`. It can be read whole (an array) or by key, and set by a script.

## Syntax

```syntax
the dragData["text" | "files" | "html" | ...]
set the dragData["text"] to <value>
set the acceptDrop to true | false
set the allowableDragActions to <actions>
the dragAction, the dragSource, the dragDestination, the dropChunk
```

## Description

When something is dragged over a card or part, it gets `dragEnter`, then `dragMove` while the pointer moves, and `dragLeave` when it leaves. A `dragEnter` handler that sets `the acceptDrop` to true accepts the drop; a field accepts dropped text on its own. On the drop, the object gets `dragDrop`, and `the dragData` holds what was dropped. `the dragAction` is `copy` (the default), `move`, `link`, or `none`.

In a web page, files and text can be dropped from the desktop or another program. Dropped files count as files the person chose, so `url "file:" & line 1 of the dragData["files"]` reads them at any user level. During the drag a browser shows a page only what kinds of data are coming, so `the dragData` has empty values in `dragEnter` and its contents at `dragDrop`.

To drag something out of a control, set `the dragData` in its `dragStart` handler, sent once the mouse has moved `the dragDelta` pixels (4 at first) with the button down. The text dragged, or `the dragImage` (an image's id, if the image is shown on the card), follows the pointer; with neither, such as for private data, a small copy of the part's look does (DRG-6). When it ends, the control gets `dragEnd`, where `the dragAction` says what was done: `copy`, `move`, `link`, or `none` if nothing took it or Escape was pressed. No `mouseUp` or `mouseRelease` is sent. `the allowableDragActions` (`"move,copy"`) says what may be done; the first is done unless a handler sets another. Setting `the acceptDrop` to true is the same as setting `the dragAction` to the first.

While something is dragged, the cursor shows what a drop would do: copy, move, link, or not allowed (DRG-11). `set the cursor` in `dragStart` shows another for the whole drag; in `dragEnter` or `dragMove`, while the pointer is over that object.

An unlocked field puts dropped text in by itself, unless a `dragDrop` handler doesn't pass the message. `the dropChunk` is where, as `char 4 to 3 of field ...`, an insertion point.

Not yet: dragging from a stack to another program, and `the dragImageOffset` is only remembered.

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
on dragStart
  set the dragData["text"] to the label of me
end dragStart
on dragEnd
  if the dragAction is "move" then set the label of me to empty
end dragEnd
```

```xtalk norun
on dragEnter
  set the acceptDrop to true
end dragEnter
on dragDrop
  put url ("file:" & line 1 of the dragData["files"]) into field "Text"
end dragDrop
```
