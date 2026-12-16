# The Script Editor

Built: step 1 (IDE-6, IDE-7; `docs/claude/04a-browser-stacks.md`). The rest is planned, from the maintainer's requests of 2026-12-16 and 17.

## Next steps, in order

1. **Colors.** Scripts are colored wherever they are edited: the Script Editor and the Message Box.
   - The engine's own lexer says what each piece is, so the colors match what the parser sees.
   - Each kind (keyword, command, function, property, message, string, number, comment, variable) has a color in light and one in dark, as theme roles do; a set of them is a scheme a person can change.
   - Only colors and styles: the font and size stay the scriptTextFont and scriptTextSize.
2. **Completion and snippets,** as the Pulsar editor's autocomplete works.
   - Words come from the text of every script open in the editor, read again as it changes: variables, handlers, custom properties, any word. The script being edited comes first.
   - Then the engine's names (`the commandNames`, `functionNames`, `propertyNames`, the messages) and the handlers on the object's message path.
   - A person's own snippets, in a plain text file they can edit: a prefix, a description, and a body with stops (`$1`, `${1:pName}`, `$0`). Tab goes from stop to stop.
   - Built-in snippets use the same form and can be overridden: the handlers for each message an object's kind gets, and the common blocks.
   - Any stack or plugin can add its own through a message, `xtCompletions`.
3. **Window mode.** A preference: a window for each script in place of tabs. Switching keeps the edits.
4. **Finding the way.** A list of the script's handlers beside it, the one with the caret marked; Go to line; Find and Replace; the selected word looked up in the dictionary; Tab puts the indentation right.

## From MetaCard's script editor

Its features were looked at for ideas (X11 license; nothing copied, see `CLEANROOM.md`): the handler list, the Go menu with recently edited objects, indentation with Tab, dictionary lookup, and Apply as a step of its own.

## Bytecode

Applying a script compiles it to bytecode in memory, as setting any script does. The saved cache (5.11) needs nothing from the editor.
