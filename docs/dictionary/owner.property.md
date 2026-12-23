---
name: owner
type: property
layer: object model
status: built
synonyms:
rules: SYN-7
compat: HyperCard, LiveCode
platforms: all
---

# owner

The object that holds this one, by its abbreviated name (`card id 2`, `group "Nav"`), as OpenXTalk gives it; empty for a stack. Applies to: every object. Read-only.

`the long owner` is the owner's long name, a full reference (`card id 2 of stack "Untitled"`); `the short owner` is its short name; `the abbr owner` (`abbrev`, `abbreviated`) is the same as `the owner` (SYN-7).

## Syntax

```syntax
the [long | short | abbr] owner of <object>
```

## Examples

```xtalk
create button "B"
put the owner of button "B"
put the long owner of button "B"
```

```output
card id 2
card id 2 of stack "Untitled"
```
