//! phantomdep CLI — flag hallucinated / phantom dependencies before you install them.

use phantomdep::registry::{HttpRegistry, OfflineRegistry, Registry};
use phantomdep::{report, scan};
use std::path::PathBuf;
use std::process::exit;

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    exit(run(&args));
}

fn run(args: &[String]) -> i32 {
    let mut path = PathBuf::from(".");
    let mut json = false;
    let mut color = true;
    let mut offline = false;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                print_help();
                return 0;
            }
            "--version" => {
                println!("phantomdep {VERSION}");
                return 0;
            }
            "--json" => json = true,
            "--no-color" => color = false,
            "--offline" => offline = true,
            other if other.starts_with('-') => {
                eprintln!("error: unknown flag '{other}'");
                return 2;
            }
            other => path = PathBuf::from(other),
        }
        i += 1;
    }

    if !path.exists() {
        eprintln!("error: path not found: {}", path.display());
        return 2;
    }

    let deps = scan::collect_deps(&path);
    if deps.is_empty() {
        eprintln!(
            "no supported manifests found under {} (looked for requirements.txt, package.json).",
            path.display()
        );
        return 0;
    }

    let reg: Box<dyn Registry> = if offline {
        Box::new(OfflineRegistry)
    } else {
        Box::new(HttpRegistry::new())
    };
    let findings = scan::classify(&deps, reg.as_ref());

    if json {
        println!("{}", report::to_json(&findings));
    } else {
        print!("{}", report::render_text(&findings, color));
    }

    if scan::has_risk(&findings) {
        1
    } else {
        0
    }
}

fn print_help() {
    println!(
        "phantomdep {VERSION}
Catch hallucinated / phantom dependencies (slopsquatting) before you install them.

USAGE:
    phantomdep [PATH] [FLAGS]

ARGS:
    PATH    File or directory to scan (default: current directory)

FLAGS:
    --offline     Skip registry lookups; only flag typosquat-shaped names
    --json        Machine-readable output
    --no-color    Disable colored output
    --version     Print version
    -h, --help    Show this help

EXIT CODES:
    0  clean (or no manifests found)
    1  phantom / typosquat dependency found
    2  usage error"
    );
}
