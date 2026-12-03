//! The command line front end, kept in the library so tests can drive it.

use std::fs;

use crate::analysis::{Budget, check, propose};
use crate::error::{Error, clip};
use crate::json::MAX_INPUT_BYTES;
use crate::report::{render_json, render_md};

const USAGE: &str = "usage:\n  perf-budget check <report.json> [--html page.html] [--budget budget.json] [--format json|md]\n  perf-budget propose <report.json> [--headroom 10]\n";

/// The result of one command line run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    /// Process exit code: 0 no findings, 1 findings, 2 usage or input error.
    pub code: i32,
    /// Text for standard output.
    pub stdout: String,
    /// Text for standard error.
    pub stderr: String,
}

#[derive(Default)]
struct Opts {
    report: Option<String>,
    html: Option<String>,
    budget: Option<String>,
    format: Option<String>,
    headroom: Option<String>,
}

/// Runs the CLI for `args` (the arguments after the program name). Never panics on input.
#[must_use]
pub fn run(args: &[String]) -> Outcome {
    match dispatch(args) {
        Ok((code, stdout)) => Outcome {
            code,
            stdout,
            stderr: String::new(),
        },
        Err(error) => Outcome {
            code: 2,
            stdout: String::new(),
            stderr: format!("error [{}]: {error}\n{USAGE}", error.code()),
        },
    }
}

fn usage(message: &str) -> Error {
    Error::Usage(message.to_string())
}

fn dispatch(args: &[String]) -> Result<(i32, String), Error> {
    let Some((command, rest)) = args.split_first() else {
        return Err(usage("missing command"));
    };
    match command.as_str() {
        "check" => check_command(rest),
        "propose" => propose_command(rest),
        "--help" | "-h" => Ok((0, USAGE.to_string())),
        other => Err(Error::Usage(format!("unknown command {}", clip(other)))),
    }
}

fn parse_opts(rest: &[String], allowed: &[&str]) -> Result<Opts, Error> {
    let mut opts = Opts::default();
    let mut iter = rest.iter();
    while let Some(arg) = iter.next() {
        if arg.starts_with("--") {
            if !allowed.contains(&arg.as_str()) {
                return Err(Error::Usage(format!("unknown option {}", clip(arg))));
            }
            let Some(value) = iter.next() else {
                return Err(Error::Usage(format!("{} needs a value", clip(arg))));
            };
            let slot = match arg.as_str() {
                "--html" => &mut opts.html,
                "--budget" => &mut opts.budget,
                "--format" => &mut opts.format,
                _ => &mut opts.headroom,
            };
            *slot = Some(value.clone());
        } else if opts.report.is_none() {
            opts.report = Some(arg.clone());
        } else {
            return Err(usage("unexpected extra argument"));
        }
    }
    Ok(opts)
}

fn read_file(path: &str) -> Result<String, Error> {
    let io_error =
        |e: std::io::Error| Error::Io(format!("cannot read {}: {:?}", clip(path), e.kind()));
    let meta = fs::metadata(path).map_err(io_error)?;
    if meta.len() > u64::try_from(MAX_INPUT_BYTES).unwrap_or(u64::MAX) {
        return Err(Error::TooLarge(format!("{} is too large", clip(path))));
    }
    fs::read_to_string(path).map_err(io_error)
}

fn check_command(rest: &[String]) -> Result<(i32, String), Error> {
    let opts = parse_opts(rest, &["--html", "--budget", "--format"])?;
    let Some(report_path) = opts.report else {
        return Err(usage("missing report path"));
    };
    let format = opts.format.as_deref().unwrap_or("json");
    if format != "json" && format != "md" {
        return Err(usage("--format must be json or md"));
    }
    let report = read_file(&report_path)?;
    let html = opts.html.as_deref().map(read_file).transpose()?;
    let budget = match opts.budget.as_deref() {
        Some(path) => Budget::from_json(&read_file(path)?)?,
        None => Budget::default(),
    };
    let findings = check(&report, html.as_deref(), &budget)?;
    let text = if format == "md" {
        render_md(&findings)
    } else {
        render_json(&findings)
    };
    Ok((i32::from(!findings.is_empty()), text))
}

fn propose_command(rest: &[String]) -> Result<(i32, String), Error> {
    let opts = parse_opts(rest, &["--headroom"])?;
    let Some(report_path) = opts.report else {
        return Err(usage("missing report path"));
    };
    let headroom = match opts.headroom.as_deref() {
        Some(text) => text
            .parse::<f64>()
            .map_err(|_| usage("--headroom must be a number"))?,
        None => 10.0,
    };
    let report = read_file(&report_path)?;
    Ok((0, propose(&report, headroom)?))
}
