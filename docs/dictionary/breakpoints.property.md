---
name: breakpoints
type: property
layer: engine
status: built
synonyms:
rules: DBG-10, DBG-11, DBG-14
compat: MetaCard, LiveCode
platforms: all
---

# breakpoints

The lines where scripts pause for the debugger.

## Syntax

```syntax
set the breakpoints to <list>
the breakpoints
```

## Description

One breakpoint a line: an object, a comma, and the line of its script, from 1. One on an empty line or a comment pauses at the next line that runs. They aren't saved in the stack. An object that doesn't exist is left out. The Script Editor's dots are the same list. Outside the IDE, where debugging is off, this does nothing.

## Examples

```xtalk norun
set the breakpoints to (the long id of button "Go") & ",3"
```

## Related

[`breakpoint`](breakpoint.command.md), [`traceReturn`](traceReturn.property.md)
