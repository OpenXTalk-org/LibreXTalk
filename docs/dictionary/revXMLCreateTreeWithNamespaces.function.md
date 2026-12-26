---
name: revXMLCreateTreeWithNamespaces
type: function
layer: standard library
status: built
synonyms:
rules: XML-5
compat: LiveCode, OpenXTalk
platforms: all
---

# revXMLCreateTreeWithNamespaces

Reads XML text as `revXMLCreateTree` does, keeping the prefixes of names.

## Syntax

```syntax
revXMLCreateTreeWithNamespaces(<xmlText>, <strict>, <makeTree>, <sendMessages>)
```

## Description

In the tree, `<n:e>` is named `n:e`, in paths and in what the other functions give; in one from `revXMLCreateTree` it is `e`.

## Examples

```xtalk
put revXMLCreateTreeWithNamespaces("<r><n:e/></r>", true, true, false) into tTree
put revXMLChildNames(tTree, "/r", return, "", false)
```

```output
n:e
```

## Related

[`revXMLCreateTree`](revXMLCreateTree.function.md)
