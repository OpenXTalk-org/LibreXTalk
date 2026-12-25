---
name: movie
type: function
layer: host
status: built
synonyms: movies
rules: PLY-12, SND-11
compat: LiveCode
platforms: all
---

# movie

The name of the videoClip that [`play`](play.command.md) is playing, or `done` when none is.

## Syntax

```syntax
the movie
the movies
```

## Description

`play videoClip` plays a videoClip's sound for now, so `the movie` is its name while that sound plays; a sound from an audioClip or a file isn't a movie. For a [player](player.object.md), ask its `paused` and `currentTime` instead.

A script that asks while something plays waits a moment each time, about 10 milliseconds, so a loop that waits for the end, as old stacks have (`repeat while the sound is not "done"`), ends when it does (SND-11).

## Examples

```xtalk
put the movie
```

```output
done
```

## Related

[`play`](play.command.md), [`sound`](sound.function.md), [player](player.object.md)
