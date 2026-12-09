# The Home stack and the IDE's folders (design)

Status: **agreed, 2026-12-09** (maintainer). Step 1 is built.
As HyperCard kept a person's settings on its Home stack, the libreXTalk IDE keeps its settings, and the lists of what was used recently, in a stack named `Home` in a folder of its own.
Unlike HyperCard's, this Home is for the IDE alone: it is never in the message path.
A person's own libraries and additions go in the message path's library layer instead.

## 1. Decisions

- **Folders of its own** (maintainer, 2026-12-09): the IDE keeps files in `libreXTalk` inside the system's preferences folder (settings, and what a person would miss) and inside its support folder (what can be made again: caches).
  The installed xTalk IDEs observed on macOS split them the same way (section 4).
- **One Home stack** (maintainer, 2026-12-09): `Home`, in the preferences folder, holds the engine's and the IDE's settings, and is the editor for them, as HyperCard's Home stack was; it also keeps the lists of recently used files.
- **Home is not in the message path** (maintainer, 2026-12-09): no stack's messages pass through it, so nothing a person's stacks do depends on what is in it, and a broken Home can't break them.
  A person's own handlers, usable from every stack, go in library stacks (`start using`, LIB-7) or back scripts (LIB-8), which the IDE will load from a folder beside Home.
- **Card pictures last for the session** (maintainer, 2026-12-09): small pictures of the cards visited, for a Recent card as in HyperCard, are kept while the IDE runs, not saved, so Home stays small.
- **In a web page** the folders are `/preferences` and `/support`, kept in the browser's storage (IDE-2): a page has no folders of its own.

## 2. Rules

| Rule | What |
|---|---|
| IDE-2 | `xtFolder(kind)`: `specialFolderPath(kind)` with `/libreXTalk` after it, made the first time; empty where the host has no such folder. A web page answers `specialFolderPath("preferences")` with `/preferences` and `"support"` with `/support`; files written under them are kept in the browser's storage and read again on the next visit; other files a page's scripts write last as long as the page. |
| HOM-1 (planned) | The Home stack: made by the standard library the first time it's needed, in `xtFolder("preferences")`; settings in one custom property set, read and written by library handlers, with a Preferences card that shows and edits them. |
| HOM-2 (planned) | Recently used: the stacks opened, newest first, at most 20, saved in Home, for a Recent Stacks card and an Open Recent menu; the Message Box's history (MSG-10) saved there too. |
| HOM-3 (planned) | Recent cards: a small picture of each card left, kept for the session, shown on a Recent card; clicking one goes to that card. |
| HOM-4 (planned) | `go home` and the other HyperCard ways of reaching Home. |
| HOM-5 (planned) | User libraries: the stacks in a `Libraries` folder beside Home are put in use (`start using`) when the IDE starts. |

## 3. Steps

1. The IDE's folders (IDE-2). **Built, 2026-12-09.**
2. The Home stack, its settings, and its Preferences card (HOM-1).
3. Recently used stacks and the Message Box's history (HOM-2).
4. Recent card pictures (HOM-3): needs the page to draw a card into a small image.
5. `go home` (HOM-4) and user libraries (HOM-5).

## 4. Observed

Seen on macOS, 2026-12-09, by the names of files and folders only (no IDE stacks or scripts were opened):

- HyperXTalk 0.9.15, OpenXTalk, OXT-Beyond 0.2.8, and LiveCode keep one settings file each in `~/Library/Preferences/<App>/` (for example `openxtalk7.rev`), a feature's own data there as plain text (`xTalkDictionary/Favs/favitems.txt`), and caches, documentation caches, and crash logs in `~/Library/Application Support/<App>/`.
  One had a second copy of its settings file named `.corrupt.1`: one file holding every setting can be lost at once.
- HC 1.1.2 (labynet.fr) keeps its settings in the system's defaults (`HCShowBalloons`, `HCWorkingFolder`), not in files.
