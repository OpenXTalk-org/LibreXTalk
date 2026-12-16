---
name: edit script
type: command
layer: engine
status: built
synonyms:
rules: IDE-6
compat: HyperCard, LiveCode, OpenXTalk
platforms: all
---

# edit script

Opens an object's script in the Script Editor.

## Syntax

```syntax
edit [the] script of <object>
```

## Description

The [Script Editor](xtEditScript.command.md) opens, or comes forward, with a tab for the script. The object can be named, or be a value holding a reference to it. The handler that asked goes on at once, with its own stack still the default one.

A handler of your own named `edit` still works: only `edit script of` and `edit the script of` mean this command.

## Examples

```xtalk
create button "Go"
set the script of button "Go" to "-- hello"
edit the script of button "Go"
put field "Script" of stack "Script Editor"
```

```output
-- hello
```

## Related

[`script`](script.property.md), [`scriptTextFont`](scriptTextFont.property.md)
