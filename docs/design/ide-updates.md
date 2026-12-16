# Keeping IDE stacks up to date: subscribing to changes

Status: a proposal, 2026-12-16; nothing here is built. The maintainer's requirement: visible IDE stacks must keep their displays current without polling and without tangled wiring, perhaps by publish and subscribe, and the IDE stays modular and extensible.

## Today

- `selectedObjectChanged` goes to the current card when the selection changes. In `ide.xt` its one handler names the stack "Inspector". A second palette would mean editing that handler: the wiring to avoid.
- A property changed by a script or in the Message Box tells nobody, so the Inspector can show an old value.

## Proposal

A stack says what it wants to hear about; whoever makes the change never knows who listens.

    on openStack
      subscribe this stack to "selection, properties"
    end openStack

    on xtSelectionChanged pObjects
      ...
    end xtSelectionChanged

- **Topics:** `selection` (what is selected), `properties` (of the selected objects), `objects` (made, deleted, renamed, layers), `stacks` (opened, closed, the topStack), `scripts` (a script compiled), `tool`. A stack may publish topics of its own: `publish "brush" with "Round"`.
- **One message for each change, not for each step.** The engine only marks a topic as changed. When the running script or event has finished, and before the screen is drawn, each subscriber gets one message for each marked topic. A script that moves 500 buttons sends one.
- **Only to stacks that can be seen.** A hidden or minimized stack gets its message when it is shown again; a closed one is unsubscribed.
- **No loops.** Changes a subscriber makes in its own stack aren't published. Changes it makes elsewhere are published once more, to the others.
- **No cost when unused:** with no subscriber to a topic, nothing is marked or sent.
- `selectedObjectChanged` still goes to the card, as OpenXTalk's scripts expect. The Inspector moves to subscribing, as the first user of this.

## Open

- The words: `subscribe` and `publish` as commands, or handlers of the standard library. To check first: what other xTalks document for this.
- Whether ordinary stacks may subscribe, not only the IDE's. Recommended: yes, with the same words, so people can write their own palettes.
