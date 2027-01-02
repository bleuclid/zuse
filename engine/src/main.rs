use serde_json::{json, Value as V};
use std::{
    env,
    error::Error,
    fs,
    path::{Path, PathBuf},
};
type Result<T> = std::result::Result<T, Box<dyn Error>>;
mod checklist;
#[cfg(target_os = "macos")]
mod counters;
mod feedback;
mod hosted;
mod judge;
mod mcp;
mod planning;
mod research;
mod router;
mod scan;
mod strict;
mod supervisor;
#[cfg(all(test, unix))]
mod test_child;

fn read(p: &Path) -> Result<V> {
    Ok(strict::parse(&fs::read(p)?)?)
}
const HELP: &str = "zuse-engine commands
  router [FLAGS]              export catalog, render or filter routes
  research [ARGS]             research public packages and local comparisons
  planning [ARGS]             plan proposals or tune deployment
  plan OUT FILE               assign measured targets to a team
  auto OUT                    continue an automated run
  route [--project DIR] [--operation ID] [--area AREA] [--bundle ID] [--summary]
  profiles [KEY]                look up measured input profiles
  scan PROJECT                  list matching Zuse Research comparisons
  profile-scan PROJECT          time source matching
  catalog                       print the embedded Zuse Research catalog
  feedback SUBCOMMAND           prepare, review, probe, connector, record, send, extract
  mcp                           serve four read-only catalog tools over stdio
  lookup OPERATION [--hosted]   search public leads, offline by default
  checklist PROJECT             generate a checklist on stdout
  validate CHECKLIST            validate a completed checklist
  judge CONFIG OLD NEW OUT      compare trusted deterministic builds
  start CONFIG PROJECT OUT      open an interactive worktree
  judge OUT METHOD              evaluate the current edit and reprofile
  status OUT | profile OUT | finish OUT
  run CONFIG PROJECT OUT        run measured trials on a clean Git project";
fn execute(args: &[String]) -> Result<V> {
    match args {
        [cmd, rest @ ..] if cmd == "router" => router::run(rest),
        [cmd, rest @ ..] if cmd == "research" => research::run(rest),
        [cmd, rest @ ..] if cmd == "planning" => planning::run(rest),
        [cmd, out, file] if cmd == "plan" => supervisor::resume(Path::new(out), cmd, Some(file)),
        [cmd, out] if cmd == "auto" => supervisor::resume(Path::new(out), cmd, None),
        [cmd, cfg, project, out] if cmd == "start" => supervisor::start(
            read(Path::new(cfg))?,
            Path::new(project),
            Path::new(out),
            false,
        ),
        [cmd, dir]
            if matches!(
                cmd.as_str(),
                "status" | "profile" | "finish" | "delegate" | "judge"
            ) =>
        {
            supervisor::resume(Path::new(dir), cmd, None)
        }
        [cmd, dir, method] if cmd == "judge" => {
            supervisor::resume(Path::new(dir), cmd, Some(method))
        }
        [cmd, rest @ ..] if cmd == "route" => scan::filter(rest),
        [cmd] if cmd == "profiles" => scan::profiles(None),
        [cmd, key] if cmd == "profiles" => scan::profiles(Some(key)),
        [cmd, cfg, project, out] if cmd == "run" => supervisor::start(
            read(Path::new(cfg))?,
            Path::new(project),
            Path::new(out),
            true,
        ),
        [cmd, p] if cmd == "checklist" => checklist::template(&scan::project(Path::new(p))?),
        [cmd, p] if cmd == "validate" => checklist::validate(&read(Path::new(p))?),
        [cmd] if cmd == "catalog" => {
            Ok(serde_json::from_str(include_str!("../optimizations.json"))?)
        }
        [cmd, q, flag] if cmd == "lookup" && flag == "--hosted" => hosted::research(q, true),
        [cmd, q] if cmd == "lookup" => scan::lookup(q),
        [cmd, p] if cmd == "scan" => scan::project(Path::new(p)),
        [cmd, p] if cmd == "profile-scan" => scan::profile(Path::new(p)),
        [cmd, cfg, base, new, out] if cmd == "judge" => judge::run(
            &read(Path::new(cfg))?,
            Path::new(base),
            Path::new(new),
            Path::new(out),
        ),
        _ => Err(HELP.into()),
    }
}
fn main() {
    let args: Vec<_> = env::args().skip(1).collect();
    if args.is_empty() || args == ["--help"] {
        println!("{HELP}");
        return;
    }
    #[cfg(target_os = "macos")]
    if args[0] == "counters" {
        if let Err(e) = counters::run(&args[1..]) {
            eprintln!("{e}");
            std::process::exit(2)
        }
        return;
    }
    if args[0] == "feedback" {
        if let Err(e) = feedback::run(&args[1..]) {
            eprintln!("Feedback not confirmed: {e}");
            std::process::exit(2)
        }
        return;
    }
    if args == ["mcp"] {
        if let Err(e) = mcp::serve() {
            eprintln!("{e}");
            std::process::exit(2)
        }
        return;
    }
    match execute(&args) {
        Ok(v) => {
            if let Some(text) = v.as_str() {
                print!("{text}")
            } else {
                println!("{v}")
            }
            if v["complete"] == false || v["passed"] == false || v["final"]["passed"] == false {
                std::process::exit(1)
            }
        }
        Err(e) => {
            eprintln!("zuse-engine: {e}");
            std::process::exit(2)
        }
    }
}
