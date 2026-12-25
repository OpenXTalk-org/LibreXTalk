---
name: sound
type: function
layer: host
status: built
synonyms:
rules: SND-2, SND-11
compat: HyperCard, LiveCode
platforms: all
---

# sound

The name of the sound that [`play`](play.command.md) is playing, or `done` when none is.

## Syntax

```syntax
the sound
```

## Description

The host says when a sound ends: `xt` when its player finishes, a web page when its `<audio>` element ends. A host with no sound is always `done`.

A script that asks while something plays waits a moment each time, about 10 milliseconds, so a loop that waits for the end, as old stacks have (`repeat while the sound is not "done"`), ends when it does (SND-11).

## Examples

```xtalk
put the sound
```

```output
done
```

## Related

[`play`](play.command.md)
