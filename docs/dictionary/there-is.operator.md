---
name: there is
type: operator
layer: core syntax, object model
status: built
synonyms: there is a, there is no, there is not a
rules: OBJ-20
compat: HyperCard, LiveCode
platforms: all
---

# there is

True when an object exists (`there is a`), or doesn't (`there is no`), instead of the error a missing object would give.

## Syntax

```syntax
there is a | an | no <object>
there is not a <object>
```

## Examples

```xtalk
create button "OK"
put there is a button "OK"
put there is no card 99
```

```output
true
true
```
