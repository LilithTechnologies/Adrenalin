use crate::args::Args;
use crate::model::Model;
use crate::ui::{self, Progress, Style};
use crate::update::{self, Mode, Store};
use crate::{lexer, par, scan};
use anyhow::{ensure, Context, Result};
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Instant;

const TOP: usize = 15;
const OVER_LIMIT: u8 = 2;

fn model_path(given: Option<PathBuf>) -> Result<(PathBuf, bool)> {
    if let Some(p) = given.or_else(|| std::env::var_os("ADRENALIN_MODEL").map(PathBuf::from)) {
        return Ok((p, false));
    }
    if let Some(p) = Store::open().ok().and_then(|s| s.model()) {
        return Ok((p, true));
    }
    let beside = std::env::current_exe().ok().and_then(|p| Some(p.parent()?.join("adrenalin.model")));
    beside.filter(|p| p.exists()).map(|p| (p, true)).context("no model yet, run `adrenalin update` or pass --model")
}

fn load(given: Option<PathBuf>) -> Result<(Model, bool)> {
    let (path, managed) = match model_path(given) {
        Err(_) if update::allowed() => {
            let spinner = Progress::new("Fetching the model", 0);
            let done = update::model::run(Mode::Asked)?;
            drop(spinner);
            eprintln!("  {}", Style::stderr().dim(done));
            model_path(None)?
        }
        found => found?,
    };
    let raw = std::fs::read(&path).with_context(|| format!("cannot read {}", path.display()))?;
    let model = Model::load(&raw).with_context(|| format!("cannot load {}", path.display()))?;
    Ok((model, managed))
}

fn target(args: &Args) -> Result<&Path> {
    let path = args.path.as_deref().context("which file or folder?")?;
    ensure!(path.exists(), "{} does not exist", path.display());
    Ok(path)
}

pub fn update(args: &Args) -> Result<ExitCode> {
    let style = Style::stdout();
    if args.rollback {
        println!("  {} {}", style.accent("✓"), update::rollback()?);
        return Ok(ExitCode::SUCCESS);
    }
    let mode = if args.check { Mode::Check } else { Mode::Asked };
    let spinner = Progress::new(if args.check { "Looking for updates" } else { "Updating" }, 0);
    let done = [update::program::run(mode, args.channel).transpose(), Some(update::model::run(mode))];
    drop(spinner);
    let mut code = ExitCode::SUCCESS;
    for result in done.into_iter().flatten() {
        match result {
            Ok(done) => println!("  {} {done}", style.accent("✓")),
            Err(e) => {
                eprintln!("  {} {e:#}", Style::stderr().error("error:"));
                code = ExitCode::FAILURE;
            }
        }
    }
    Ok(code)
}

pub fn scan(args: &Args) -> Result<ExitCode> {
    let root = target(args)?;
    par::set_threads(args.threads.unwrap_or(0));
    let (model, managed) = load(args.model.clone())?;
    let start = Instant::now();
    let per_line = args.lines || root.is_file();
    let paths = scan::collect(root);
    let progress = Progress::new("Scanning", paths.len());
    let report = scan::scan(&model, root, &paths, per_line, &|| progress.tick());
    drop(progress);

    let mut out = BufWriter::new(std::io::stdout().lock());
    if args.json {
        serde_json::to_writer_pretty(&mut out, &report)?;
        writeln!(out)?;
    } else {
        let style = Style::stdout();
        if per_line {
            let base = if root.is_file() { root.parent().unwrap_or(root) } else { root };
            for f in &report.files {
                ui::lines(&mut out, f, &std::fs::read(base.join(&f.path))?, &style)?;
            }
        }
        ui::summary(&mut out, &report, &style, args.top.unwrap_or(TOP), start.elapsed())?;
    }
    out.flush()?;
    drop(out);

    if update::allowed() {
        update::daily(managed);
    }
    let over = args.fail_above.is_some_and(|limit| report.ai_percent > limit);
    Ok(if over { ExitCode::from(OVER_LIMIT) } else { ExitCode::SUCCESS })
}

pub fn dump(args: &Args) -> Result<ExitCode> {
    let src = std::fs::read(target(args)?)?;
    let (model, _) = load(args.model.clone())?;
    let lines = lexer::split_lines(&src);
    let l = lexer::lex(&lines);
    let (code, o) = scan::analyse(&model, &lines);
    let post = model.posterior(&o, &model.prior());
    let text: Vec<_> = l.ids.iter().map(|&i| l.table[i as usize].0).collect();
    let class: Vec<_> = l.ids.iter().map(|&i| l.table[i as usize].1).collect();
    println!("{}", serde_json::json!({
        "lexemes": text, "class": class, "recency": l.recency, "line_off": l.line_off, "code": code,
        "evidence": o.evidence.v, "hazard": o.hazard, "posterior": post.v, "verdict": o.verdict,
    }));
    Ok(ExitCode::SUCCESS)
}
