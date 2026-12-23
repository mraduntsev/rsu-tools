# rsu-tools

> **The project is in development.** The versions published here are `0.1.x`
> snapshots: the window and the command line work on the export files they were
> tested with, the set of commands and the shape of the output may change
> without notice, and a file the program writes is read before anyone relies on
> it. The software is provided as is under the MIT licence, without a warranty
> that it suits a particular structure, a particular building or a particular
> set of exports. What leaves the office is the responsibility of the engineer
> who signs it.

Russian: [README.ru.md](README.ru.md) · Chinese: [README.zh.md](README.zh.md)

Reads the exports of a structural analysis model and writes a report a designer
can hand over: a `.docx` on the governing values of the load combinations —
where each peak is reached, in which combination, and which element holds it.

No analysis program is started and no model is modified: the exports are the
whole interface. The report lands in `отчеты/` next to the folder of the data,
not inside it — otherwise a second run would read its own output as input.

The product is the window: a designer picks the folder in it, builds the report
and opens it. The command line is the same engine for a caller that has no
window — a continuous integration run or another program. It is not a second
product.

The workbook split by marks (`.xlsx`) is not built in this version: the report
is the only output.

## Build and run

```bash
cargo build --release
cargo run --release --bin rsu-tools            # the window
cargo run --release --bin rsu-tools-cli -- version
```

Prebuilt archives for Windows (x64 and x86), Linux (x64) and macOS (arm64 and
x64) are attached to the tags of the repository.

## Command line

| Command | Writes | Today |
|---|---|---|
| `read --data <DIR>` | nothing; prints what the reader found in the folder | works |
| `extremes --data <DIR>` | nothing; prints the governing values and the summary of the columns | works |
| `report --data <DIR> [--out <DIR>] [--name <NAME>]` | the `.docx` | works |
| `run --data <DIR> [--out <DIR>] [--name <NAME>]` | the `.docx`, and a summary on stderr | works |
| `mcp --automation-read-root <DIR> --automation-write-root <DIR>` | the automation interface | exits `3`: no tools yet |
| `version` | the version | works |

Without `--out` the report goes to `отчеты/` next to the folder of the data;
without `--name` the title is `экстремумы_РСУ`.

## Layout

```
crates/core         numbers: comma, thousands, em dash for no data
crates/config       where the inputs and the outputs live
crates/model        nodes and bars
crates/xlsx         workbooks in, tables out
crates/extremes     governing values and statistics
crates/report       the document
crates/engine       the whole run
crates/ui           palette, text, screens
apps/rsu-tools      the window
apps/rsu-tools-cli  the headless front
```

## Development

```bash
```

The gate refuses a dirty tree and writes `target/gate/<commit>.json`. Read

## Licence

MIT. See `LICENSE`.
