---
name: doMenu
type: message
layer: object model, standard library
status: built
synonyms:
rules: MNU-8, MNU-9, MNU-14
compat: HyperCard, LiveCode
platforms: all
---

# doMenu

Sent to the current card when a menu item with no menu message and no menuPick handler is chosen, or when `doMenu` names an item no menu has.

## Syntax

```syntax
on doMenu pItem, pMenu
  <statements>
end doMenu
```

## Examples

```xtalk
set the script of this stack to "on doMenu pItem; put chose && pItem; end doMenu"
doMenu "Anything"
```

```output
chose Anything
```

## Related

[`doMenu`](doMenu.command.md), [`menuPick`](menuPick.message.md)
