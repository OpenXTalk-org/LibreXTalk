---
name: stackFiles
type: property
layer: object model
status: built
synonyms: 
rules: STF-1
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# stackFiles

The files of other stacks its scripts name, one stack a line: its name, a comma, and its file. Applies to: stacks.

## Syntax

```syntax
the stackFiles of <stack>
set the stackFiles of <stack> to <list>
```

## Description

When a script names a stack that isn't in memory, in `go stack "Prices"` or `field 1 of stack "Prices"`, the engine looks for it in the stackFiles and reads its file. It looks in the list of the stack whose script runs, then of its main stack, then of the `defaultStack` and its main stack. The stack named may be a substack in that file.

A path that isn't absolute starts at the folder of the stack that has the list, not at the `defaultFolder`. Reading the file needs the same leave as opening it by its path (user level 6).

## Examples

```xtalk
set the stackFiles of this stack to "Prices,prices.oxtstack" & return & "Help,docs/help.oxtstack"
put item 1 of line 2 of the stackFiles of this stack
```

```output
Help
```
