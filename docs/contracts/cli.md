# Contract: the headless command

`rsu-tools-cli` is the interface a person and a program use when there is no
window. The window calls the same engine crate; it holds no logic of its own.

## Commands

| Command | Does | Exit |
|---|---|---|
| `read --data <DIR>` | prints what the reader found in the folder, and writes nothing | 0 on success |
| `extremes --data <DIR>` | prints the governing values, the element that holds each and the summary of the six columns, and writes nothing | 0 on success |
| `report --data <DIR> [--out <DIR>] [--name <NAME>]` | reads the workbooks and writes the `.docx` | 0 on success |
| `run --data <DIR> [--out <DIR>] [--name <NAME>]` | the same in one pass, with the checks of the whole run | 0 on success |
| `mcp` | automation interface on stdin and stdout | see below |
| `version` | prints the version | 0 |

- `--data` is the folder that holds the workbooks of the governing combinations.
  `--out` defaults to the reports folder next to it (`rsu-config::reports_dir_for`).
  `--name` is the title of the report and the name of its file; it defaults to
  `экстремумы_РСУ`. A title that cannot become a file name — empty, with a
  separator, with a trailing dot, with a control character, or a name Windows
  keeps for a device (`CON`, `NUL`, `LPT1`, also with an extension and in any
  case) — is refused with exit `1` and is not cleaned up silently.
- `read` is how a folder is checked before a report: one line per workbook — the
  sheet, the number of rows, the number of elements and the range of element
  numbers — then the totals. It writes nothing, so it is safe on a folder that is
  still being filled. A workbook that does not carry the columns of the contract
  ends it with exit `1` and the header the workbook does have.
- `extremes` prints three blocks over the rows of every workbook together: the
  smallest and largest value of each force with the row it comes from and how
  many rows reach it; the element that holds each end, the second element and
  the margin between them; and the summary of the column — count, ends, mean, σ,
  p01/p25/p50/p75/p99 and the number of zeros. A force that no row carries is
  absent from all three blocks rather than shown as zero.
- A path that does not exist is an error with the path in the message, not a
  run over an empty folder.
- There is no `split`: this version builds one file, the report,
  and nothing else.

## Automation interface

`mcp` starts the interface that another program drives. It refuses to start
without both roots:

| Argument | Meaning |
|---|---|
| `--automation-read-root <DIR>` | the only subtree the interface may read |
| `--automation-write-root <DIR>` | the only subtree it may write |

Exit codes: `0` clean end of input, `2` a missing or empty root, `3` the
interface has no tools yet. A process that can read any file on the machine is
not handed to another program, so the roots are not optional and there is no
default for them.

## Output of a run

- One line per written file, the full path, on standard output.
- A warning on standard error for every input that was skipped, with the file
  name and the reason. A skipped file is never silent: the report would
  otherwise look complete while a part of the model is missing.
- Nothing else on standard output: a caller parses it.

## Exit codes

| Code | Meaning |
|---|---|
| 0 | every requested file was written |
| 1 | a file could not be read or written; the message names it |
| 2 | the command line is wrong, or a required root is missing |
| 3 | the command exists but is not implemented yet |
