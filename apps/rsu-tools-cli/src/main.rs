//! Headless interface of rsu-tools.

use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Debug, Parser)]
#[command(
    name = "rsu-tools-cli",
    version,
    about = "Headless interface of rsu-tools"
)]
struct Cli {
    /// Root the automation interface may read.
    #[arg(long, global = true, value_name = "DIR")]
    automation_read_root: Option<PathBuf>,
    /// Root the automation interface may write.
    #[arg(long, global = true, value_name = "DIR")]
    automation_write_root: Option<PathBuf>,
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Start the automation interface on standard input and output.
    Mcp,
    /// Print what the reader finds in a folder of workbooks, and write nothing.
    Read {
        /// Folder that holds the workbooks of the governing combinations.
        #[arg(long, value_name = "DIR")]
        data: PathBuf,
    },
    /// Print the governing values of a folder and the summary of the columns.
    Extremes {
        /// Folder that holds the workbooks of the governing combinations.
        #[arg(long, value_name = "DIR")]
        data: PathBuf,
    },
    /// Read the workbooks of a folder and write the report document.
    Report {
        /// Folder that holds the workbooks of the governing combinations.
        #[arg(long, value_name = "DIR")]
        data: PathBuf,
        /// Folder of the report; the reports folder next to the data by default.
        #[arg(long, value_name = "DIR")]
        out: Option<PathBuf>,
        /// Title of the report, which is also the name of the file.
        #[arg(long, value_name = "NAME", default_value = rsu_engine::DEFAULT_TITLE)]
        name: String,
    },
    /// The same run as `report`, with a summary of what was read.
    Run {
        /// Folder that holds the workbooks of the governing combinations.
        #[arg(long, value_name = "DIR")]
        data: PathBuf,
        /// Folder of the report; the reports folder next to the data by default.
        #[arg(long, value_name = "DIR")]
        out: Option<PathBuf>,
        /// Title of the report, which is also the name of the file.
        #[arg(long, value_name = "NAME", default_value = rsu_engine::DEFAULT_TITLE)]
        name: String,
    },
    /// Print the version.
    Version,
}

fn main() {
    let cli = Cli::parse();
    match cli.command {
        Command::Read { data } => match rsu_tools_cli::read(&data) {
            Ok(()) => {}
            Err(message) => {
                eprintln!("read: {message}");
                std::process::exit(1);
            }
        },
        Command::Extremes { data } => match rsu_tools_cli::extremes(&data) {
            Ok(()) => {}
            Err(message) => {
                eprintln!("extremes: {message}");
                std::process::exit(1);
            }
        },
        Command::Report { data, out, name } => {
            match rsu_tools_cli::report(&data, out.as_deref(), &name) {
                Ok(written) => println!("{}", written.file.display()),
                Err(message) => {
                    eprintln!("report: {message}");
                    std::process::exit(1);
                }
            }
        }
        Command::Run { data, out, name } => {
            match rsu_tools_cli::report(&data, out.as_deref(), &name) {
                Ok(written) => {
                    println!("{}", written.file.display());
                    eprintln!(
                        "run: {} workbooks, {} rows, {} elements",
                        written.books, written.rows, written.elements
                    );
                }
                Err(message) => {
                    eprintln!("run: {message}");
                    std::process::exit(1);
                }
            }
        }
        Command::Version => println!("{}", env!("CARGO_PKG_VERSION")),
        Command::Mcp => {
            let roots = rsu_tools_cli::require_roots(
                cli.automation_read_root.as_deref(),
                cli.automation_write_root.as_deref(),
            );
            match roots {
                Ok(()) => {
                    eprintln!("mcp: the automation interface has no tools yet");
                    std::process::exit(3);
                }
                Err(message) => {
                    eprintln!("mcp: {message}");
                    std::process::exit(2);
                }
            }
        }
    }
}
