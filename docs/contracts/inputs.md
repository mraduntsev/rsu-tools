# Contract: the inputs

The files the tool reads. Every name below is resolved by `rsu-config`; no
module spells a path itself.

## Folder layout

```
<project>/
  data/
    lira_tab/                  text exports of the model
    силы_с_жесткостью.csv     forces with stiffness, optional
    xlsx/                      workbooks with governing forces
  отчёты/                      output, next to data/
```

The reports sit next to `data/`, not inside it: a second run must not pick up
its own output as input.

## Text exports in `data/lira_tab`

| File | Columns (0-based) | Holds |
|---|---|---|
| `uzly_koordinaty.txt` | 0,1,2,3 | node number, X, Y, Z in metres |
| `elementy_tip_uzly.txt` | 0,1,2 | element number, type number, `node1,node2` |
| `zhostkosti.txt` | — | stiffness number to type and profile |
| `karta.txt` | — | stiffness to mark and section, fields split by a tab |
| `марки_элементы.csv` | 0,3,2 | mark name, element number, stiffness number; `;` separator, at least 18 columns |
| `vysotnye_otmetki.txt` | — | storey elevations |

- The marks table holds no section: the section comes from the stiffness map
  through the stiffness number.
- A tab separates a mark from its section inside the stiffness map, because
  the section itself contains spaces (`200 x 50`).
- Names of stiffnesses are typed by a person in the analysis model. They are
  matched character by character: `Р5_С5` with a Cyrillic `С` is not
  `P5_C5` with a Latin one, and a mismatch must fail, not pass quietly.

## Workbooks in `data/xlsx`

- One sheet holds the governing forces; its name is given by the
  configuration, and when it is not found the longest sheet is read.
- The header row names the columns. Service columns carry numbers that are
  identifiers, not forces: `КОЭ`, `ЭЛЕМ`, `НС`, `КРТ`, `СТ`, `КС`, `Г`,
  `ЗАГРУЖЕНИЯ`. A force column is a column whose header is not a service name
  and which has at least one number below it.
- Column header format: `N, т` — the part before the comma is the force, the
  part after is the unit. Synonyms of service names are folded to one name
  before the decision (`коэ`/`кэ` to `КОЭ`).
- A column whose header ends with `ЖЁСТКОСТЬ_№`, `СЕЧЕНИЕ_ТИП`, `МАТЕРИАЛ`,
  `ПОЛКА`, `СТЕНКА` is service even though it holds numbers.

## Forces with stiffness

`силы_с_жесткостью.csv` is an optional flat alternative to the workbooks: one
row per element and combination, the axial force and the stiffness number in
named columns. It is read when the folder of workbooks is absent.

## What is not an input

- The analysis program itself. The tool never runs it and never writes into
  its folder; the exports are the whole interface.
- A file from a real project, in a test. Tests build their own model.
