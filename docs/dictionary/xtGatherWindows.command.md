---
name: xtGatherWindows
type: command
layer: standard library
category: ide
status: built
synonyms:
rules: WIN-36
compat:
platforms: all
---

# xtGatherWindows

Gathers every window shown into a diagonal stack near the top left of the screen: Windows > Gather All Windows in the web IDE.

## Syntax

```syntax
xtGatherWindows
```

## Description

Each window keeps its size and its place front to back, and moves so its outer top left, title bar and all, is 8 pixels inside the top left of the working screenRect ([`screenRect`](screenRect.function.md)), 24 pixels further down and right for each window in front of the backmost: the title bars step down the screen, the front window's last and lowest. Palettes and modal dialogs float above other windows, so they take the last steps, after the ordinary windows, where they cover no other title bar. A window whose title bar would pass the bottom of the screen starts a new run at the top. Minimized and hidden windows stay where they are. The IDE's own windows are gathered too.

Where there is no screen (as under `xt` with no host information), the top left is 0,0.

## Examples

```xtalk
create stack "Notes"
set the rect of stack "Notes" to 300,300,400,350
xtGatherWindows
put the rect of stack "Notes"
```

## Related

[`xtWindowMenu`](xtWindowMenu.function.md), [`xtKeepOnScreen`](xtKeepOnScreen.command.md)
