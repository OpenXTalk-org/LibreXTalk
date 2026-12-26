---
name: XMLCreateTreeWithNamespaces
type: function
layer: standard library
status: built
synonyms: revXMLCreateTreeWithNamespaces
rules: XML-5
compat: LiveCode, OpenXTalk
platforms: all
---

# XMLCreateTreeWithNamespaces

Reads XML text as `XMLCreateTree` does, keeping the prefixes of names.

## Syntax

```syntax
XMLCreateTreeWithNamespaces(<xmlText>, <strict>, <makeTree>, <sendMessages>)
```

## Description

In the tree, `<n:e>` is named `n:e`, in paths and in what the other functions give; in one from `XMLCreateTree` it is `e`.

## Examples

```xtalk
put XMLCreateTreeWithNamespaces("<r><n:e/></r>", true, true, false) into tTree
put XMLChildNames(tTree, "/r", return, "", false)
```

```output
n:e
```

## Related

[`XMLCreateTree`](XMLCreateTree.function.md)
