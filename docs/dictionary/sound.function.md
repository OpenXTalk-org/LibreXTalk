---
name: sound
type: function
layer: host
status: built
synonyms:
rules: SND-2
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

## Examples

```xtalk
put the sound
```

```output
done
```

## Related

[`play`](play.command.md)
