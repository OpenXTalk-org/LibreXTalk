---
name: xtCompleteFor
type: property
layer: object model
status: built
synonyms: xtCompletionText
rules: IDE-9
compat:
platforms: all
---

# xtCompleteFor

The kind of object a field's script is for, such as `button`: words and snippets are then offered as someone types in the field. Empty at first, for none. Applies to: fields.

## Syntax

```syntax
set the xtCompleteFor of <field> to <kind>
set the xtCompletionText of <field> to <text>
```

## Description

The field's [`xtColorScript`](xtColorScript.property.md) must be true too. After two letters, a list by the caret shows what fits: snippets for that kind of object, the words already in the script, and the language's own. The letters typed need only be in the word in order: `bgc` finds `backgroundColor`.

- Tab puts in the one marked; the up and down arrows mark another, and then Return puts it in too. Return alone types a new line, as ever. Escape closes the list.
- In a snippet, Tab goes to its next stop and Shift-Tab to the one before.

`the xtCompletionText` of the field is other text to take words from. The Script Editor gives the other open scripts and the handlers its object can call.

## Examples

```xtalk
create field "Sample"
set the xtColorScript of field "Sample" to true
set the xtCompleteFor of field "Sample" to "button"
put the xtCompleteFor of field "Sample"
```

```output
button
```

## Related

[`xtSnippets`](xtSnippets.property.md)
