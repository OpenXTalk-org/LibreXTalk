---
name: xtShowEnvironment
type: command
layer: standard library
category: ide
status: built
synonyms: xtEnvironmentTree, xtEnvironmentIds, xtEnvironmentInfo, xtMessagePathOf, xtEnvKind, xtEnvName, xtEnvPad, xtEnvLines, xtEnvStackOf, xtEnvBuild, xtEnvStackTree, xtEnvCardTree, xtEnvGroupTree, xtEnvControl, xtEnvMediaTree, xtEnvClipInfo
helpers: xtReplaceClip
rules: EVW-1, EVW-2, EVW-3, EVW-4, EVW-5, EVW-6, EVW-7, EVW-8
compat:
platforms: all
---

# xtShowEnvironment

Opens the Environment Viewer: every open stack as a tree, and the engine's side of things. Tools > Environment Viewer calls it.

## Syntax

```syntax
xtShowEnvironment
xtEnvironmentTree(<with IDE stacks>)
xtEnvironmentIds(<with IDE stacks>)
xtEnvironmentInfo(<object reference>)
xtMessagePathOf(<object reference>)
xtEnvClipInfo(<clip reference>)
```

## Description

The viewer is a palette. Its **Objects** tab shows each main stack, its cards in order, then its substacks; on each card, its controls, with each group holding its own and the background's controls among them. A control's number is the one `control 4 of card 3` uses. Click a row to go to its card and select the control there; double-click it to open the [Inspector](xtShowInspector.command.md). The buttons edit the chosen object's script, show or hide it, go to its card, open the Inspector, or delete it (after asking; a stack isn't deleted from here). A stack's sounds and movies (its audioClips and videoClips, those imported with a HyperCard stack's resources among them) are under **media**, after its cards: choose one to see its kind of file and size, and for a WAV sound its samples, rate, length, and the note it was recorded at; **Play** plays it, and a second click stops it. **Replace** asks for a file and puts its sound or movie in the clip, read and checked as [`import`](import.command.md) does; the clip's name, script, and other properties stay, so scripts that play it go on working. **IDE stacks** shows the IDE's own stacks too. The viewer follows changes by [subscribing](subscribe.command.md), so it never asks on a timer; **Refresh** reads everything again.

The **Environment** tab shows the libraries (`the stacksInUse`), the front and back scripts, the kinds of part loaded (`the loadedExtensions`), and the message path of the object last chosen.

For extensions: `xtEnvironmentTree` gives the tree as an array, with keys the [arrayEditor](arrayEditor.object.md) shows (numbers with leading zeros, no commas); `xtEnvironmentIds` gives each row's path, a tab, and its long id. `xtEnvironmentInfo` gives the Environment tab's array, and `xtMessagePathOf` the objects a message to an object passes, one per line, ending with the standard library and the engine. `xtEnvClipInfo` gives what the details pane shows for a clip, a line each.

## Examples

```xtalk
create stack "Env A"
create button "One"
create button "Two"
put xtEnvironmentTree(false) into tTree
put the keys of tTree["stack" && quote & "Env A" & quote]["card 1"] into tKeys
sort lines of tKeys
put tKeys
put the last line of xtMessagePathOf(the long id of button "One")
```

```output
1 button "One"
2 button "Two"
the engine
```

## Related

[`xtShowInspector`](xtShowInspector.command.md), [`arrayEditor`](arrayEditor.object.md), [`subscribe`](subscribe.command.md), [`stacksInUse`](stacksInUse.function.md), [`loadedExtensions`](loadedExtensions.function.md)
