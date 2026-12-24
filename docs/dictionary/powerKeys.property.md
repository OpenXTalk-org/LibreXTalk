---
name: powerKeys
type: property
layer: engine
status: built
synonyms: 
rules: SET-6
compat: HyperCard, LiveCode
platforms: all
---

# powerKeys

Whether the paint tools' keyboard shortcuts work. Kept for HyperCard stacks; it has no effect.

## Syntax

```syntax
the powerKeys
set the powerKeys to true | false
```

## Description

True to start, as OpenXTalk's Dictionary gives it. Setting it changes the value and nothing else (SET-6), as in OpenXTalk. From HyperCard 1.0.

## Examples

```xtalk
set the powerKeys to false
put the powerKeys
```

```output
false
```
