---
name: systemAppearanceChanged
type: message
layer: object model, host
status: built
synonyms:
rules: THM-6
compat: LiveCode (name as remembered; to check against OXT's documentation)
platforms: all
---

# systemAppearanceChanged

Sent to the current card when the system switches between light and dark.

## Syntax

```syntax
on systemAppearanceChanged
  <statements>
end systemAppearanceChanged
```

## Description

The host sends it when the appearance it reports really changes: in a web page, when the browser's light or dark setting changes. A handler in the card, its background, the stack, or the standard library can react, for example to pick other images. Nobody has to handle it: stacks whose `stackAppearance` is `system` are redrawn in the new look either way. Stacks set to `light` or `dark` keep their look.

## Examples

```xtalk
set the script of this stack to "on systemAppearanceChanged; put the effective stackAppearance of me; end systemAppearanceChanged"
send systemAppearanceChanged to this card
```

```output
light
```

## Related

[`systemAppearance`](systemAppearance.function.md), [`stackAppearance`](stackAppearance.property.md), [`effective`](effective.keyword.md)
