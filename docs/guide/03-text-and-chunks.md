# Text and chunks

xTalk reads text the way people do: by characters, words, items, and lines. Each of these is a **chunk**, and a chunk expression names one, such as `word 2 of tSentence`. You can read a chunk, change it, or delete it, and the rest of the text stays as it was.

## Reading chunks

```xtalk
put "The quick brown fox" into tSentence
put word 2 of tSentence
put char 1 to 3 of tSentence
put the number of words in tSentence
```

```output
quick
The
4
```

The chunks, from smallest to largest, are [`char`](../dictionary/char.chunk.md), [`word`](../dictionary/word.chunk.md), [`item`](../dictionary/item.chunk.md), and [`line`](../dictionary/line.chunk.md). Words are separated by spaces, items by commas, and lines by returns. `char 1 to 3` is a **range**; any chunk can have one.

Items are handy for short lists. Another separator works too: set [`the itemDelimiter`](../dictionary/itemDelimiter.property.md) to it, and set it back after.

```xtalk
put item 2 of "apples,pears,plums"
set the itemDelimiter to ";"
put item 2 of "a;b;c"
set the itemDelimiter to ","
```

```output
pears
b
```

Lines are for longer lists, one entry on each line:

```xtalk
put "one" & return & "two" & return & "three" into tList
put line 3 of tList
put the number of lines in tList
```

```output
three
3
```

Asking for a chunk that isn't there is not an error: you get empty, and the script goes on.

```xtalk
put "one" & return & "two" into tList
put the number of chars in line 9 of tList
```

```output
0
```

## Changing text

`put` can put text `into` a chunk, which replaces it, or `before` or `after` it. [`delete`](../dictionary/delete.command.md) takes a chunk out.

```xtalk
put "Hello" into tGreeting
put " world" after tGreeting
put "J" into char 1 of tGreeting
put tGreeting
delete word 2 of tGreeting
put tGreeting
```

```output
Jello world
Jello
```

[`replace`](../dictionary/replace.command.md) changes every copy of some text, and [`sort`](../dictionary/sort.command.md) puts lines or items in order:

```xtalk
put "a,b,c" into tLetters
replace "," with " and " in tLetters
put tLetters
put "pear" & return & "apple" & return & "fig" into tFruit
sort lines of tFruit
put tFruit
```

```output
a and b and c
apple
fig
pear
```

## Finding text

[`is in`](../dictionary/is-in.operator.md) and [`contains`](../dictionary/contains.operator.md) say whether some text is there; [`offset`](../dictionary/offset.function.md) says at which character it starts, and [`wordOffset`](../dictionary/wordOffset.function.md) at which word.

```xtalk
put "brown" is in "The quick brown fox"
put "The quick brown fox" contains "cat"
put offset("brown", "The quick brown fox")
put wordOffset("fox", "The quick brown fox")
```

```output
true
false
11
4
```

For a kind of text instead of exact text, such as any number, use a regular expression. [`matchText`](../dictionary/matchText.function.md) says whether it is there and puts the parts in parentheses into variables; [`replaceText`](../dictionary/replaceText.function.md) changes every match:

```xtalk
if matchText("Flight BA 142", "([A-Z]+) (\d+)", tLine, tNumber) then put tNumber
put replaceText("a1b22c", "\d+", "-")
```

```output
142
a-b-c
```

[`filter`](../dictionary/filter.command.md) keeps the lines or items that match a pattern, or that pass a test you write, with each piece in turn in `each`:

```xtalk
put "3,12,7,20" into tScores
filter items of tScores where each > 5
put tScores
```

```output
12,7,20
```

[`merge`](../dictionary/merge.function.md) fills in a text with values:

```xtalk
put 3 into tCount
put merge("You have [[tCount]] messages.")
```

```output
You have 3 messages.
```

## Words with punctuation, sentences, and quotes

A plain `word` keeps whatever is stuck to it, such as a comma, and keeps text in quotes together as one word. For words as a reader sees them, without the punctuation, use [`trueWord`](../dictionary/trueWord.chunk.md); for sentences and paragraphs, [`sentence`](../dictionary/sentence.chunk.md) and [`paragraph`](../dictionary/paragraph.chunk.md).

```xtalk
put word 1 of "Hello, world!"
put trueWord 1 of "Hello, world!"
put sentence 2 of "It rained. Then it stopped."
put "say" && quote & "hello there" & quote && "loudly" into tLine
put word 2 of tLine
```

```output
Hello,
Hello
Then it stopped.
"hello there"
```

[`token`](../dictionary/token.chunk.md) splits text the way a script is split, into names, numbers, and symbols, and [`segment`](../dictionary/segment.chunk.md) is a word that ignores extra spaces.

## Text from old Macs

Text from a HyperCard stack or an old Mac file uses the **MacRoman** character set, not Unicode. [`textDecode`](../dictionary/textDecode.function.md) turns it into ordinary text, and [`macToISO`](../dictionary/macToISO.function.md) and its partners convert single characters, as OpenXTalk's do:

```xtalk
put textDecode(numToChar(138), "MacRoman")
```

```output
ä
```

Stacks that libreXTalk imports from HyperCard are converted for you.

## Reading XML

[`XMLCreateTree`](../dictionary/XMLCreateTree.function.md) reads XML text and gives you a number for it. With that number and a path, you can ask for what is in it:

```xtalk
put "<list><i>One</i><i>Two</i></list>" into tText
put XMLCreateTree(tText, true, true, false) into tTree
put XMLNodeContents(tTree, "/list/i[2]")
XMLDeleteTree tTree
```

```output
Two
```

If the text can't be read, you get a line that begins with `xmlerr` instead of a number.

## Keeping records in a database

For more than a few hundred records, an SQLite database is faster than a text file, and other programs can read it too. [`openDatabase`](../dictionary/openDatabase.function.md) opens a file, making it if needed, and gives you a number for it:

```xtalk
put openDatabase("sqlite", ":memory:") into tDB
executeSQL tDB, "create table pets (name text, age integer)"
put "Rex" into tName
executeSQL tDB, "insert into pets values (:1, 4)", "tName"
put dataFromQuery(tab, return, tDB, "select name from pets where age < 10")
closeDatabase tDB
```

```output
Rex
```

Use a file such as `"~/Documents/pets.db"` where the example has `":memory:"`, which keeps nothing. Give values by the names of variables, as with `"tName"` here, rather than joining them into the SQL: then a quote in someone's name can't break it.

Databases work in `xt`, the native apps, and web pages. In a web page, put the file in `specialFolderPath("support")`, so it is still there on the next visit; browsers keep only about 5 MB, so it suits small databases.
