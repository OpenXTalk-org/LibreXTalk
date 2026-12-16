---
name: publish
type: command
layer: engine
status: built
synonyms:
rules: PUB-3
compat:
platforms: all
---

# publish

Tells whoever subscribes to a topic that it has changed.

## Syntax

```syntax
publish <topic> with <value>
publish <topic>
```

## Description

The topic is any name but those the engine publishes itself, listed at [`subscribe`](subscribe.command.md). The script that publishes needn't know who subscribes; with nobody, nothing happens. The subscribers are told when the script has finished.

## Examples

```xtalk
create stack "Picker"
set the script of this stack to "on picked pTopic, pColor; put pColor; end picked"
subscribe stack "Picker" to "color" with message "picked"
publish "color" with "teal"
```

```output
teal
```

## Related

[`subscribe`](subscribe.command.md), [`unsubscribe`](unsubscribe.command.md)
