# Contract: the report document

What the report file must contain. The source of the numbers is
`contracts/inputs.md`; this file is about the document.

## Shape

- One `.docx` file per run, written next to the data folder, into `отчеты/`
  (`rsu-config::reports_dir_for`). The folder name is Russian because the reader
  opens it, not the program, and it is spelled the way the original tool spells
  it, without `ё`.
- The file is named after the report title, and the title comes from the
  `--name` argument of the command, defaulting to `экстремумы_РСУ`. The title
  is not taken from a folder name: a folder is a place, a title is a claim about
  the content.
- The original also wrote the same report as Markdown. We write the document
  only: a second copy of the same text drifts from the first one.

- A4, portrait, margins 2 cm. A header with the product name on the left and
  the report title on the right, a rule under it, and a footer with the page
  number as a Word field — the number is computed by the reader, not stored.
- The title block is a table of requisites: product, purpose, version,
  report title, generated at, number of files read. A table, not a run of
  lines: consecutive lines merge into one paragraph in Word.

## Sections, in this order

The document is a title block, then one block per file, then the comparison of
the set. A block of a file answers about that file: the run reads several
workbooks, and an extreme of the set is not an extreme of any one of them. The
reference tool writes the same shape — `md_head` and the sections of every
dataset in turn, then one comparison (`the original tool`,
`build_markdown`) — and the document of the reference set is
`.artifacts/ex/example/Экстремумы_РСУ.md`.

A block of a file is its heading `Файл: <name>.xlsx` and four lines: sheet,
rows, elements with the range of their numbers, and the forces it carries with
their units. Sections 2 to 7 follow, about that file.

1. **Files read** — name, sheet, rows, elements, element range. Once, before the
   blocks: it is the list of what the run read, and a block that named itself
   would answer the same question twice. A file whose rows gave no analysis
   keeps its row here with the reason.
2. **Governing values and the row they come from** — for every force, min,
   max, range, mean, `|max|`; and the full row of the record where each is
   reached (element, section, criterion, group, side, load cases).
3. **By load group** — which group the peak belongs to.
4. **By criterion** — which combination gives the peak, worst `top` rows.
5. **Who holds the peak** — the element that reaches it, the margin to the
   second one measured in the direction of the extreme (a maximum above its
   second element, a minimum below it, so the margin is never negative), and
   the share the second one holds. The share is an em dash when the two point
   the other way: a value of the opposite sign is not a share of the extreme.
6. **Total loading of a row** — index `S`, the worst row that is not a peak
   of any single force.
7. **Summary** — range, mean, σ, quartiles p25/p50/p75, tails p01/p99, share
   of zeros.
8. **Comparison** — once, after the blocks, and only when more than one file was
   read: percentages against the first file. The heading counts the files the
   table holds, not the files that were read: a file whose rows say nothing is
   named below the table with the reason, so a file that could not be compared
   does not read as a file that was not read. The analysis of a file is made
   once, by the run, and the writer does not compute it again.

A run writes the sections the caller asks for, and three of them are not a
choice: 1, 2 and 7 are written always. A document that does not say what it read
or what the numbers are is not a report. Section 8 is written when more than one
file was read. A section is left out of a block when that file cannot fill it,
so a block of a file with no load groups does not promise them. The writer
answers with the number of tables it put into the package, and that number is
the only count of tables in the program: the window prints it, and no screen
counts tables of its own.

## Numbers in the document

- Four digits after the comma for a force, one for a percentage, none for a
  count. The comma is the decimal separator, thousands are split by a
  non-breaking space (`rsu-core::format_number`). The digits are held once, in
  `rsu_core::FORCE_DIGITS`, `PERCENT_DIGITS`, `COUNT_DIGITS`, `SCORE_DIGITS`
  (three, for the index `S`) and `RATIO_DIGITS` (two, for `σ/ср`): a caller that
  writes a number of digits itself is a defect, and the tests of `rsu-tools-cli`
  and `rsu-report` fail on one. The scan is `rsu_core::literal_digits`, one
  function for both crates.
- A percentage is written by `rsu_core::format_share`, which takes a share of
  the whole (`0..=1`) and multiplies it by a hundred itself, so a caller cannot
  forget the factor.
- A value that is not there is an em dash. Zero means zero, and a dash means
  "no data"; the two are never mixed.
- A percentage carries a sign and a non-breaking space before `%`, so the
  sign does not wrap alone. A comparison column writes its sign always
  (`rsu_core::format_delta`): a bare number does not say whether a file is
  heavier or lighter than the first one, and `+0,0 %` says that this file is
  the base rather than that the column is a share.
- Units come from the column header of the export: `т` and `т*м` are written
  as they are, and a `*` is escaped so it does not turn into italics.

## Text in the document

- The text of a cell is written as it is, with the characters XML reserves
  escaped. A character XML 1.0 forbids is dropped: it carries no text, and a
  part that holds one is refused by every reader while the run reports that it
  wrote a document.
- A line feed inside a cell is a line break, not a space. A set of loadings
  pasted from two lines stays two lines.

## Prohibited

- A name of an analysis package, of its vendor or of its file format, in the
  document body, the header or the footer. The header carries the product name
  and the title the command was given, nothing else.
- A value that no file produced. A section with no data is left out, not
  filled with a placeholder.
- A conclusion about the structure. The document reports forces and their
  context; whether the section is adequate is not its subject.
