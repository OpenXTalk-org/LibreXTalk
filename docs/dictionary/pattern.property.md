---
name: pattern
type: property
layer: engine
status: partial
synonyms: 
rules: SET-6
compat: HyperCard
platforms: all
---

# pattern

The pattern the paint tools fill with: a number in HyperCard's palette of 40 patterns, 12 (black) to start.

## Syntax

```syntax
the pattern
set the pattern to <1 to 40>
```

## Description

Remembered for HyperCard stacks (SET-6); the paint tools fill with `the brushPattern` and `the brushColor` and don't use it yet. A number outside 1 to 40 is an error. From HyperCard 1.0; its default of 12 is remembered from HyperCard's palette, to check against the 1987 User's Guide.

## Examples

```xtalk
set the pattern to 3
put the pattern
```

```output
3
```

