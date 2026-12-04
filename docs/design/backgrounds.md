# Backgrounds as groups (design draft)

Status: **built, 2026-12-04** (OBJ-32, OBJ-33), except `set the layer`, so a script can't move a background in front yet. The maintainer's point: MetaCard, LiveCode, and OpenXTalk use groups to provide backgrounds for HyperCard compatibility. This draft moves libreXTalk to that model. Sources: OXT-Beyond's dictionary (`backgroundBehavior`, `sharedBehavior`, `sharedText`, `place`, `remove`) and the observations in CLEANROOM.md (WIN-12, WIN-13).

## 1. Today, and what is wrong with it

A `background` is its own kind of object, and each card uses exactly one.

| Problem | Effect |
|---|---|
| **A background field has one text for all cards.** | Text put into it on one card replaces it on every card. HyperCard and OXT keep a text per card, so address books and the like don't work. |
| A card can't show two shared groups. | Importing an OXT stack keeps the first background group of each card, and drops the others with a note. |
| A shared group without `backgroundBehavior` can be on one card only. | Importing keeps it on the first card, with a note. |
| `place`, `remove`, `backgroundBehavior`, and `sharedBehavior` don't exist. | Scripts using them don't run. |

## 2. The model

- **A background is a group** with `backgroundBehavior` true. There is no separate kind inside the engine; `background 1`, `this background`, and `bkgnd field 1` stay as ways to refer to one.
- **A shared group belongs to the stack**, not to a card. Each card has one list, back to front, of everything on it: its own controls and the shared groups placed on it. A group that isn't shared belongs to its card, as now.
- **Layers:** a background is behind the card's own controls, as in HyperCard, unless a script moves it. A new background goes to the back, and so do the backgrounds a new card gets. `set the layer of group "Nav" to top` can bring one forward on the current card only, as in OXT. A group's controls stay together: nothing from the card goes between them.
  - Observed in OXT-Beyond (2026-12-04): a background group made after a button had layer 2, in front of it. On a new card it had layer 1, behind the card's button. Moving it to the top or bottom on one card left the other card's order alone.
  - So one thing differs from OXT: there, a new group starts in front, whether or not it becomes a background.
- `backgroundBehavior` true makes `sharedBehavior` true too. Only top-level groups can have either.
- **A new card gets the current card's background groups**, and no others.
- **Message path:** control, its groups, the card, the card's background groups, the stack. (With several, in which order: to observe in OXT.)
- **Messages:** `openBackground` and its relatives (WIN-13) once for each background group that changes.
- **HyperCard is the simple case:** a card with one background group.

## 3. Text and hilites for each card

- A field in a shared group has a text for each card unless its `sharedText` is true. The same for a checkbox or radio button and `sharedHilite`.
- Defaults, as in OXT: `sharedText` is false, `sharedHilite` is true.
- Reading the field means the text on its current card; `field "Notes" of card 3` means the one on card 3.
- Both are saved with the card in stack files.

## 4. Stack files

- Old files keep opening: an `xt-background` becomes a background group, and a card's `xt-background="5"` becomes its list of one.
- New files write the list, `xt-background="5 7"`, and the texts kept for each card. An older libreXTalk can't read a list, so the format number goes up.
- OXT import keeps every shared group on every card, and the texts of each card.

## 5. Steps

Each is its own pull request, with tests and dictionary pages.

1. **Text for each card** (`sharedText`, `sharedHilite`), with today's backgrounds. The largest gain, and nothing in it is thrown away later.
2. **Backgrounds become groups** inside the engine. Nothing a script does today changes.
3. **Several groups on a card**: `place`, `remove`, `backgroundBehavior`, `sharedBehavior`, layers, drawing, the message path, and files.
4. **OXT import** keeps them all.

The `place` in pull request #152 replaces a card's background. It waits for step 3, where `place` adds a group, as in LiveCode.

## 6. Decided

- **No empty backgrounds** (maintainer, 2026-12-04): a new stack starts without a background, as in OXT, and a stack that doesn't use backgrounds doesn't get one. An empty background in an older file (no parts, no script, no name) is dropped when the stack opens. `this background` on a card without one is an error that says so. This comes with step 3, when a script can give a card a background.
- **A script can move a background in front** of the card's own controls, as in OXT (section 2).
