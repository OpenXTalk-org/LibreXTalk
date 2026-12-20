---
name: xtShowConsole
type: command
layer: standard library
category: ide
status: built
synonyms: xtShowWarnings
rules: IDE-3, IDE-19
compat:
platforms: all
---

# xtShowConsole

Shows the IDE's Console, the window with the engine's warnings and errors: Tools > Console.

## Syntax

```syntax
xtShowConsole
```

## Description

In the native IDE on macOS, where every stack has a window of its own, the IDE page's own window is the Console: it starts hidden, out of the way, and its close box hides it again instead of quitting (Quit still quits). `xtShowConsole` shows it and brings it to the front. In a web page, and in the IDE built with every stack in one window, the Console is part of the page, already in view, and nothing happens.

File > Show Warnings turns the warnings in the Console off and on; it is on at first and kept between visits, and errors always show. `xtShowWarnings()` says whether it is on, and `xtShowWarnings(false)` turns it off.

A stack or add-on may call it, or handle it to show its messages its own way.

## Examples

```xtalk
xtShowConsole
put "shown"
```

```output
shown
```

## Related

[`xtShowDictionary`](xtShowDictionary.command.md)
