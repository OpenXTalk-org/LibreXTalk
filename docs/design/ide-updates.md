# Keeping stacks up to date: subscribing to changes

Built 2026-12-16 (PUB-1 to PUB-5), for ordinary stacks as well as the IDE's (maintainer). The requirement: visible IDE stacks keep their displays current without polling and without tangled wiring, and the IDE stays modular and extensible. The words are documented in the dictionary: `subscribe`, `unsubscribe`, `publish`.

    subscribe stack "Inspector" to "selection,properties" with message "xtInspect"
    publish "brush" with "Round"

- **PUB-1, topics.** A stack says what it wants to hear about; whoever makes the change never knows who listens. The engine publishes `selection`, `properties`, `objects`, `stacks`, `scripts`, `tool`, `windows` (PUB-6), and `textSelection` (PUB-7). The subscriber names its message, as every callback does, so no message name can clash with another dialect's (`selectionChanged` is a field's, in OpenXTalk).
- **PUB-2, once for each script.** When the running script or event has finished, and before the screen is drawn, each subscriber gets one message for all that changed. The engine compares how things are with how they were, so a change undone in the same script is no news.
- **PUB-3, topics of one's own.** `publish` with a value; the newest one is sent.
- **PUB-4, only to stacks that can be seen.** A hidden or minimized one is told when it is shown; a closed one's subscriptions end.
- **PUB-5, no endless loops.** A subscriber isn't told of its own changes, and two that answer each other stop after three turns each.
- **PUB-6, windows** (2026-12-22): each stack's rect, whether it is shown or minimized, and which stacks are in memory and open; the screens themselves change with `desktopChanged`.
- **PUB-7, the text selection** (2026-12-22): the field and the characters selected. The page sends `selectionChanged` only when something hears it (EVT-12); a subscriber to `textSelection` counts as hearing it.
- With no subscriber to a topic nothing is compared, kept, or sent.
- `selectedObjectChanged` still goes to the card, for OpenXTalk's scripts.

For new IDE stacks: subscribe as the window opens, draw everything from one handler, and publish what others may want to know rather than setting their controls.

Not yet: while a script runs for a long time, waits included, subscribers hear only at its end (a script waiting for a dialog or a menu is the exception).
