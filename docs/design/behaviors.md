# Behaviors (design)

Status: **built, 2026-12-23** (BHV-1 to BHV-5 in `docs/claude/07-object-model.md`), from OXT-Beyond's dictionary; the order around front scripts and groups is still to check in OXT-Beyond, and binary stacks' behaviors aren't imported yet.

## What

OpenXTalk's and LiveCode's `the behavior` of an object is another object (a button, or a script-only stack) whose script acts as the object's parent script: handlers it has run with `me` being the object that got the message.
One script, many objects: a stack's sprites, list rows, or custom controls share their code this way, and real OXT stacks use it widely, so it is a compatibility gap to fill early.
A behavior's script object can have a behavior of its own, making a chain.

SenseTalk does the same with **helpers**: an object names several helper objects, and messages it doesn't handle go on to them (from the maintainer's notes, 2026-12-15).

## Proposal

- Build OXT's `behavior` first (OXT compatibility comes first), as a link in the message path right after the object's own script: the object, then its behavior chain, then its part kind's handlers (`scripted-parts.md` 3), then on outwards.
  OXT's exact order (behaviors and front scripts, behaviors of groups and cards) to be checked in OXT-Beyond before building.
- `me` in a behavior's handler is the object that got the message, and script-local variables belong to each object, as in OXT (to check).
- SenseTalk-style helpers could come later as a list of behaviors on the same machinery, if they don't clash.
- Imported stacks keep their behaviors as references to the scripts, with a note when the script isn't found (5.12).
