---
name: userModify
type: property
layer: engine
status: built
synonyms: 
rules: SET-6
compat: HyperCard, LiveCode
platforms: all
---

# userModify

In HyperCard, whether a locked stack can be changed for a while; kept for its stacks, with no effect.

## Syntax

```syntax
the userModify
set the userModify to true | false
```

## Description

It is always true: a script can set it to true or false without an error, and it stays true (SET-6), as OpenXTalk's Dictionary says of its own. From HyperCard 2.0.

## Examples

```xtalk
set the userModify to false
put the userModify
```

```output
true
```
