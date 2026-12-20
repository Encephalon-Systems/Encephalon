# The original corpus

Ordinary English prose for measuring the engine (`make corpus`,
`prose_scan`). It replaces the old `history_files` corpus, which was deleted
because it was other people's copyrighted text.

## Rules

1. **Every sentence here is original.** Written for this repository; nothing
   is pasted, paraphrased line by line, or transcribed from a book, article,
   website, dataset or model output of a copyrighted work. Facts are fine;
   someone else's wording is not.
2. **Never edit a sentence to make it pass.** A corpus tuned to the engine
   measures nothing. Fix a sentence only if it is itself wrong English (a
   typo, a broken agreement), and say so in the commit.
3. **Write it as people write, not as the engine likes.** Relative clauses,
   passives, fronted phrases, quotations, contractions, numbers, dates,
   parentheses, lists, dialogue. Do not run new text through the validator
   before adding it.
4. **Add, don't replace.** New files or new paragraphs at the end, so a
   change in the pool is visible in `docs/CORPUS_CHANGELOG.md`.

Every corpus file is Markdown (this README is .txt so the scanner skips it), read by the engine's own Markdown reader (the same
path `:read` uses), so headings, lists and bold label lead-ins are exercised
as well as plain paragraphs.

## Files

| File | Register |
| --- | --- |
| `stories.md` | short narratives, past tense, dialogue |
| `science.md` | expository, present tense, definitions |
| `town_history.md` | history of an invented town, dates and numbers |
| `instructions.md` | how-to, imperatives, lists |
| `letters.md` | letters and opinion, first and second person |
| `news.md` | invented local news, reported speech, passives |
| `places.md` | description, long noun phrases |
| `conversation.md` | everyday talk, questions, contractions |
