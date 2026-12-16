# The Script Editor

Built: the editor (IDE-6), the font and size of scripts (IDE-7), and their colors with sets people can add (IDE-8; `docs/claude/04a-browser-stacks.md`). The rest is planned, from the maintainer's requests of 2026-12-16 and 17.

## Next steps, in order

1. **Completion and snippets,** as the Pulsar editor's autocomplete works.
   - Words come from the text of every script open in the editor, read again as it changes: variables, handlers, custom properties, any word. The script being edited comes first.
   - Then the engine's names (`the commandNames`, `functionNames`, `propertyNames`, the messages) and the handlers on the object's message path.
   - A person's own snippets, in a plain text file they can edit: a prefix, a description, and a body with stops (`$1`, `${1:pName}`, `$0`). Tab goes from stop to stop.
   - Built-in snippets use the same form and can be overridden: the handlers for each message an object's kind gets, and the common blocks.
   - Any stack or plugin can add its own through a message, `xtCompletions`.
2. **Window mode.** A preference: a window for each script in place of tabs. Switching keeps the edits.
3. **Finding the way.** A list of the script's handlers beside it, the one with the caret marked; Go to line; Find and Replace; the selected word looked up in the dictionary; Tab puts the indentation right.

## From MetaCard's script editor

Its features were looked at for ideas (X11 license; nothing copied, see `CLEANROOM.md`): the handler list, the Go menu with recently edited objects, indentation with Tab, dictionary lookup, and Apply as a step of its own.

## Bytecode

Applying a script compiles it to bytecode in memory, as setting any script does. The saved cache (5.11) needs nothing from the editor.
