---
name: compact
type: command
layer: engine
status: built
synonyms: 
rules: CMP-2
compat: HyperCard, MetaCard, LiveCode, OpenXTalk
platforms: all
---

# compact

Takes out the unused space in a stack. A stack has none here, so it only checks that there is such a stack; it is here for scripts that use it.

## Syntax

```syntax
compact <stack>
```

## Examples

```xtalk
compact this stack
put "done"
```

```output
done
```
