mod args;
mod build;
mod commands;
mod engine;
mod lexer;
mod model;
mod par;
mod scan;
mod ui;
mod update;
mod walk;

use anyhow::{bail, Result};
use std::process::ExitCode;
use ui::Style;

#[global_allocator]
static ALLOC: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn run() -> Result<ExitCode> {
    update::clean();
    let args = args::parse(std::env::args_os().skip(1))?;
    match args.cmd.as_str() {
        "scan" => commands::scan(&args),
        "update" => commands::update(&args),
        "dump" => commands::dump(&args),
        "" | "help" => {
            print!("{}", args::help(&Style::stdout()));
            Ok(ExitCode::SUCCESS)
        }
        "version" => {
            println!("adrenalin {}", build::name());
            Ok(ExitCode::SUCCESS)
        }
        other => bail!("unknown command {other}, see adrenalin --help"),
    }
}

fn main() -> ExitCode {
    run().unwrap_or_else(|e| {
        eprintln!("  {} {e:#}", Style::stderr().error("error:"));
        ExitCode::FAILURE
    })
}
