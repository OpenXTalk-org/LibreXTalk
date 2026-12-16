---
name: xtCompletions
type: function
layer: standard library
category: ide
status: built
synonyms: xtEditorCompletes, xtCallableHandlers
rules: IDE-9
compat:
platforms: all
---

# xtCompletions

More text for the Script Editor to take words from as a script is typed. Empty as it is: a library stack can have its own.

## Syntax

```syntax
xtCompletions(<object>)
```

## Description

The Script Editor calls it with the object whose script is shown, and offers the words in what it gives. `xtCallableHandlers(<object>)` gives the handlers that object's script can call, which the editor offers too.

## Examples

```xtalk norun
function xtCompletions pObject
  return "myLibraryCommand,myLibraryFunction"
end xtCompletions
```
