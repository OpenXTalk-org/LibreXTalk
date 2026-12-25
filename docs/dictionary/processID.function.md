---
name: processID
type: function
layer: engine, host
status: built
synonyms:
rules: SYS-8
compat: LiveCode, OpenXTalk
platforms: all
---

# processID

The number the system knows the running program by.

## Syntax

```syntax
the processID
processID()
```

## Description

Another program can use the number to tell this one apart, for example in a file that says who is using something.

It is empty in a web page: a page is no process of its own.

## Examples

```xtalk norun
put the processID
```

```output
4711
```

## Related

[`openProcessIDs`](openProcessIDs.function.md), [`kill`](kill.command.md)
