---
name: xtConfirmQuit
type: command
layer: standard library
category: ide
status: built
synonyms: xtQuitNow, xtWarnAboutUnsaved
rules: IDE-4
compat:
platforms: all
---

# xtConfirmQuit

Asks before the IDE quits with stacks that have changes not saved.

## Syntax

```syntax
xtConfirmQuit
```

## Description

When the person chooses Quit in the native IDE, or closes the window of the IDE built with every stack in one window, the page lists their stacks whose [`xtChanged`](xtChanged.property.md) is true, leaving out the IDE's own (the Tour, Tools, Menubar, Message Box, and Dictionary). With none it quits at once; otherwise it calls `xtConfirmQuit`, which names them in an alert with Cancel and Quit, and quits (`xtQuitNow`) only on Quit. In a web page, closing or reloading the page asks the browser's own question instead.

The warning is optional: File > Warn About Unsaved Stacks turns it off and on, and is checked while it is on, as it is at first. `xtWarnAboutUnsaved()` says whether it is on; `xtWarnAboutUnsaved(false)` and `xtWarnAboutUnsaved(true)` set it. The page keeps the setting between visits.

A stack or add-on may handle `xtConfirmQuit` to ask its own way, or save its stacks first.

## Examples

```xtalk
put xtWarnAboutUnsaved()
```

```output
true
```

## Related

[`xtChanged`](xtChanged.property.md), [`xtShowConsole`](xtShowConsole.command.md)
