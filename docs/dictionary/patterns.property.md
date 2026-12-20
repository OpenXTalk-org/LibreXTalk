---
name: patterns
type: property
layer: object model
status: built
synonyms:
rules: PAT-1, PAT-2
compat: MetaCard, LiveCode, OpenXTalk
platforms: all
---

# patterns

All eight patterns of an object at once, one a line. Applies to: every object except clips.

## Syntax

```syntax
the patterns of <object>
set the patterns of <object> to <value>
the effective patterns of <object>
```

## Description

The lines are, in order: [`forePattern`](forePattern.property.md), [`backPattern`](backPattern.property.md), [`hilitePattern`](hilitePattern.property.md), [`borderPattern`](borderPattern.property.md), [`topPattern`](topPattern.property.md), [`bottomPattern`](bottomPattern.property.md), [`shadowPattern`](shadowPattern.property.md), and [`focusPattern`](focusPattern.property.md). Each is the id of an image, or empty when the object doesn't set it. Setting them leaves those whose line is empty as they are.

## Examples

```xtalk
create button "B"
set the patterns of button "B" to empty & return & 1001
put the backPattern of button "B"
```

```output
1001
```

## Related

[`colors`](colors.property.md), [`effective`](effective.keyword.md)
