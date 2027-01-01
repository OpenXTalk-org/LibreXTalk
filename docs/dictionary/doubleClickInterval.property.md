---
name: doubleClickInterval
type: property
layer: engine, backend
status: built
synonyms: 
rules: EVT-30
compat: LiveCode, OpenXTalk
platforms: all
---

# doubleClickInterval

How soon a second click must follow for the two to be a double-click.

## Syntax

```syntax
the doubleClickInterval
set the doubleClickInterval to <milliseconds>
```

## Description

In milliseconds, 500 at first.

## Examples

```xtalk
put the doubleClickInterval
set the doubleClickInterval to 300
put the doubleClickInterval
```

```output
500
300
```

## Related

[`doubleClickDelta`](doubleClickDelta.property.md), [`mouseDoubleUp`](mouseDoubleUp.message.md)
