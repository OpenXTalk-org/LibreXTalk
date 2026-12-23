---
name: visible
type: property
layer: object model
status: built
synonyms: vis, invisible, inv
rules: EFF-5, SYN-4
compat: HyperCard, LiveCode
platforms: all
---

# visible

Whether the object is shown. Applies to: stacks and controls.


`vis` is its short form. `invisible` (`inv`) is its opposite, as in OpenXTalk: setting one sets the other, and only `visible` is kept (SYN-4).
## Syntax

```syntax
the visible of <object>
set the visible of <object> to <value>
```

`the effective visible` is false when the object or a group it is in is hidden ([`effective`](effective.keyword.md)).

## Examples

```xtalk
create button "B"
set the visible of button "B" to false
put the visible of button "B"
```

```output
false
```

## Related

[`show`](show.command.md), [`hide`](hide.command.md)
