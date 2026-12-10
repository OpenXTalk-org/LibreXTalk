---
name: xtWindowMenu
type: function
layer: standard library
category: ide
status: built
synonyms:
rules: WIN-35, MNU-23
compat:
platforms: all
---

# xtWindowMenu

The text of the web IDE's Windows menu, for the windows open now.

## Syntax

```syntax
xtWindowMenu()
```

## Description

First comes Gather All Windows ([`xtGatherWindows`](xtGatherWindows.command.md)). Then, after a separator, a person's own windows, front to back; then, after another, the IDE's own (the Message Box, the Tools palette, the Dictionary) when any is open. Hidden stacks are left out; a minimized one is listed. The front window is checked (`!c`), and an `&` in a name is doubled, so it isn't taken for a mnemonic.

The IDE's Windows menu sets its text to this when it gets `mouseDown`, which the page sends a menu just before it opens (MNU-23); choosing a window calls [`xtShowWindow`](xtShowWindow.command.md). The native app's own menus don't get `mouseDown` yet, so there the Windows menu lists the windows as they were when it was last opened on the page.

## Examples

```xtalk
create stack "Notes"
put xtWindowMenu()
```

```output
Gather All Windows
-
!cNotes
Untitled
```

## Related

[`xtShowWindow`](xtShowWindow.command.md), [`xtGatherWindows`](xtGatherWindows.command.md), [`windows`](mainStacks.function.md)
