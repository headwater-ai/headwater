---
id: SPEC-FIX-destinations
doc_type: design_spec
---

# Destinations that a binder reads in more than one way

One file, two spellings: [the one whose name holds a space](../notes/a%20spaced.md) is `a spaced.md` on the disk, and [the one whose name holds the escape](../notes/a%20literal.md) is a different file whose name is the three characters themselves. Both resolve, and neither reading of a destination alone would bind both.

And a third destination, [one whose escape names nothing](../notes/a%20missing.md), where no file stands under either reading. It is reported, because a decode that swallowed a real miss on its way past would be worse than the false positive it removes.

A query string is not part of a filename: [a destination that carries one](00-first.md?v=2) names the file its path names, and [a query on a path that stands nowhere](../notes/no-such-note.md?v=2) is still reported, with no query string inside the name it reports.

A destination that opens with a separator is written from the root of the corpus: [one that names a file there](/graph/spec/01-second.md) binds to that file, and [one that names nothing there](/graph/notes/no-such-root-file.md) is reported as the author wrote it, with none of this document's own directory in front of it.
