---
name: lockMenus
type: property
layer: engine
status: built
synonyms:
rules: LCK-4, LCK-7
compat: LiveCode
platforms: all
---

# lockMenus

Whether the menu bar stays as it is while a script changes its menus. The same as `lock menus` and `unlock menus`.

## Syntax

```syntax
the lockMenus
set the lockMenus to true | false
```

## Description

While it is true, the menu bars on the screen, each stack's own and the default one, are drawn as they were when it was set (LCK-7). The menus themselves do change, and are shown once it is false. It is false again when the last handler ends (LCK-4).

OpenXTalk's dictionary says it is true unless set; OXT-Beyond 9.7.1 gives false, as here.

## Examples

```xtalk
lock menus
put the lockMenus
unlock menus
put the lockMenus
```

```output
true
false
```

## Related

[`lockScreen`](lockScreen.property.md), [`lock messages`](lock-messages.command.md)
