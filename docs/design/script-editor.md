# The Script Editor

Built: the editor (IDE-6), the font and size of scripts (IDE-7), their colors with sets people can add (IDE-8), completion and snippets (IDE-9), a window for each script as a preference (IDE-10), the list of handlers (IDE-11), line numbers (IDE-25), Find and Replace with Go to Line (IDE-13), indentation with Tab (IDE-15), and dictionary lookup (IDE-16; `docs/claude/04a-browser-stacks.md`). The rest is planned, from the maintainer's requests of 2026-12-16 and 17.

## Next steps

A Go menu with the objects whose scripts were edited lately, as MetaCard's editor has.

## From MetaCard's script editor

Its features were looked at for ideas (X11 license; nothing copied, see `CLEANROOM.md`): the handler list, the Go menu with recently edited objects, indentation with Tab, dictionary lookup, and Apply as a step of its own.

## Bytecode

Applying a script compiles it to bytecode in memory, as setting any script does. The saved cache (5.11) needs nothing from the editor.
