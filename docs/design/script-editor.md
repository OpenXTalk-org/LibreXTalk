# The Script Editor

Built: the editor (IDE-6), the font and size of scripts (IDE-7), their colors with sets people can add (IDE-8), and completion and snippets (IDE-9; `docs/claude/04a-browser-stacks.md`). The rest is planned, from the maintainer's requests of 2026-12-16 and 17.

## Next steps, in order

1. **Window mode.** A preference: a window for each script in place of tabs. Switching keeps the edits.
2. **Finding the way.** A list of the script's handlers beside it, the one with the caret marked; Go to line; Find and Replace; the selected word looked up in the dictionary; Tab puts the indentation right.

## From MetaCard's script editor

Its features were looked at for ideas (X11 license; nothing copied, see `CLEANROOM.md`): the handler list, the Go menu with recently edited objects, indentation with Tab, dictionary lookup, and Apply as a step of its own.

## Bytecode

Applying a script compiles it to bytecode in memory, as setting any script does. The saved cache (5.11) needs nothing from the editor.
