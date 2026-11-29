---
name: stackAppearance
type: property
layer: object model
status: built
synonyms:
rules: THM-4
compat: libreXTalk
platforms: all
---

# stackAppearance

Light or dark for the stack: `system` (follow the system's appearance), `light`, or `dark`. Applies to: stacks.

## Syntax

```syntax
the stackAppearance of <object>
set the stackAppearance of <object> to <value>
```

## Examples

```xtalk
set the stackAppearance of this stack to "dark"
put the stackAppearance of this stack
```

```output
dark
```

## Related

[`effective`](effective.keyword.md), [`systemAppearance`](systemAppearance.function.md)
