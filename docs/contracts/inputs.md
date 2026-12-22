# Contract: the inputs

The files the tool reads. Every name below is resolved by `rsu-config`; no
module spells a path itself.

## What is read

One folder of workbooks of the governing combinations — in the reference set,
`example`, five files. The folder is chosen in the
window or given to the command line. There is no other input: no model export,
no marks table, no stiffness map.

## Folder layout

```
<chosen folder>/
  *.xlsx                      workbooks of the governing combinations
отчеты/                       next to it, never inside
```

The output folder sits next to the data folder, not inside it: a second run must
not pick up its own output as input.

The lock file Excel writes beside a workbook it has open (`~$name.xlsx`) is not
a workbook: it carries the extension of one and no sheet, so it is skipped and
does not stop the folder.

The workbooks are read in the order of their names, and a run of digits in a name
is read as a number: `book2` comes before `book10`, where the order of a
dictionary puts `book10` first. The comparison of the report is made against the
first file, so this order decides which file that is. Text parts are compared
without case, as the file system compares names; two names that differ only by
case are ordered by the name as it is spelled.

## The workbook

- One sheet per workbook holds the rows; its name is `Стержни`. When it is not
  found, the longest sheet is read and the name is reported — the choice is
  never silent.
- The header row names the thirteen columns, in this order:

  | Column | Holds |
  |---|---|
  | `ЭЛЕМ` | element number |
  | `НС` | load case |
  | `КРТ` | criterion (combination) |
  | `СТ` | side |
  | `КС` | load-case set |
  | `Г` | load group, `A1`, `B1`, `D1` |
  | `N, т` | axial force |
  | `MK, т*м` | torque |
  | `MY, т*м` | bending moment, y |
  | `QZ, т` | shear, z |
  | `MZ, т*м` | bending moment, z |
  | `QY, т` | shear, y |
  | `ЗАГРУЖЕНИЯ` | the set of loadings that produced the row |

- Service columns carry numbers that are identifiers, not forces: `КОЭ`,
  `ЭЛЕМ`, `НС`, `КРТ`, `СТ`, `КС`, `Г`, `ЗАГРУЖЕНИЯ`, and any header ending with
  `ЖЁСТКОСТЬ_№`, `СЕЧЕНИЕ_ТИП`, `МАТЕРИАЛ`, `ПОЛКА`, `СТЕНКА`. A force column
  is a column whose header is not a service name and which has at least one
  number below it, so a wider export reads without a change of code.
- Column header format: `N, т` — the part before the comma is the force, the
  part after is the unit.
- Synonyms of service names are folded to one name before the decision
  (`коэ`/`кэ` to `КОЭ`).

A workbook is an input when it has the sheet `Стержни` — or, when the export
names it otherwise, the longest sheet, as above — a header in the first row that
names the thirteen columns of the table above, and a finite number in every force
cell. A cell that parses to `NaN` or to an infinity is not a number of the
export: `NaN` is not a value at all, and `1e400` is past the largest `f64`, so
either one would spread through every statistic of the column while looking like
a value the sheet gave. Anything else is not an export of the analysis program:
the run stops and the message names the workbook, the sheet and the row. When
there is no row to name, it names the workbook and the sheet. Guessing is not a
fallback.

## What the workbook does not hold

A mark, a section, a profile, a storey, a node number, coordinates. The export
of the governing combinations is by element, and so is every table of the
in a screen or in a test is a fact about nothing.

## Not an input of this version

| File | Was read by | Why not here |
|---|---|---|
| `uzly_koordinaty.txt`, `elementy_tip_uzly.txt` | `rsu-tab` | the export carries no nodes or bars |
| `zhostkosti.txt`, `karta.txt` | `rsu-tab` | no stiffness, no section |
| `марки_элементы.csv` | `rsu-tab` | no marks |
| `vysotnye_otmetki.txt` | `rsu-split` | no storeys |
| `силы_с_жесткостью.csv` | `rsu-xlsx` | the workbooks are the whole input |

the original tool did. `rsu-config` holds no path of a file this version does
not read: the names of the split tab and of the marks table left with `U02`,
and `W13` took the last two of them, which no caller had asked for.

## What is not an input

- The analysis program itself. The tool never runs it and never writes into its
  folder; the workbooks are the whole interface.
- A file from a real project, in a test. Tests build their own workbook.
