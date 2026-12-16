---
name: unsubscribe
type: command
layer: engine
status: built
synonyms:
rules: PUB-1
compat:
platforms: all
---

# unsubscribe

Stops telling an object about changes it subscribed to.

## Syntax

```syntax
unsubscribe from <topics>
unsubscribe <object> from <topics>
```

## Description

Closing a stack ends its subscriptions by itself.

## Examples

```xtalk
create stack "Brushes"
palette stack "Brushes"
subscribe stack "Brushes" to "brush, pen" with message "showIt"
unsubscribe stack "Brushes" from "brush, pen"
publish "pen" with 3
put "nobody heard"
```

```output
nobody heard
```

## Related

[`subscribe`](subscribe.command.md), [`publish`](publish.command.md)
