---
name: editBackground
type: property
layer: engine
status: partial
synonyms: editBkgnd, editBg
rules: SET-6
compat: HyperCard, LiveCode
platforms: all
---

# editBackground

Whether new parts go on the background (HyperCard's `editBkgnd`).

## Syntax

```syntax
the editBackground
set the editBackground to true | false
```

## Description

Synonyms `editBkgnd` and `editBg`. Remembered for HyperCard stacks, which set it with no stack (SET-6); partial: parts created meanwhile still go on the card, and OpenXTalk's form, `the editBackground of <stack>`, isn't built. False to start. From HyperCard 1.0.

## Examples

```xtalk
set the editBkgnd to true
put the editBackground
```

```output
true
```
