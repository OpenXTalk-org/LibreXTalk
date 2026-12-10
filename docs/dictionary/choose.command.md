---
name: choose
type: command
layer: engine
status: partial
synonyms: tool
rules: TL-1, TL-2, EDM-1 to EDM-11
compat: HyperCard, MetaCard, LiveCode
platforms: all
---

# choose

Chooses a tool, as HyperCard and LiveCode scripts do: `choose browse tool`, `choose pointer tool`. `the tool` gives the current one, and can be set.

## Syntax

```syntax
choose <name> tool
choose (<expression>) tool
set the tool to <name>
```

## Description

With the pointer tool, the mouse selects controls instead of using them: click one, Shift-click more, or drag a box around them. Drag what is selected to move it, or a handle to resize it (with Shift, in proportion); the arrow keys move it by a pixel, and Delete deletes it. `undo` takes these back. Palettes and dialogs still work as usual. Other tools are only remembered. Choosing another tool sends `newTool`. A tool's name can be worked out in parentheses, as MetaCard's palette does: `choose (the short name of the target) tool`; "browse" and "browse tool" are the same (TL-2). Tools other than browse need user level 4.

## Examples

```xtalk
choose pointer tool
put the tool
```

```output
pointer tool
```

## Related

[`newTool`](newTool.message.md)
