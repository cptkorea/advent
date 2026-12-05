use std::path::PathBuf;
use std::process::ExitCode;

use bootstrap::{scaffold, Scaffolded};
use clap::Parser;

#[derive(Parser, Debug)]
#[command(about = "Scaffold solutions/src/yYEAR/dayN and register it.")]
struct Args {
    /// Puzzle year, for example 2026
    #[arg(long)]
    year: u32,

    /// Advent day, 1-25
    #[arg(long)]
    date: u8,
}

fn main() -> ExitCode {
    let args = Args::parse();
    let repo_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .canonicalize()
        .expect("workspace root exists");
    let solutions_src = repo_root.join("solutions").join("src");

    match scaffold(&solutions_src, args.year, args.date) {
        Ok(created) => {
            print_created(&repo_root, &created, args.date);
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("{err}");
            ExitCode::FAILURE
        }
    }
}

fn print_created(repo_root: &std::path::Path, created: &Scaffolded, date: u8) {
    let show = |path: &std::path::Path| {
        path.strip_prefix(repo_root)
            .unwrap_or(path)
            .display()
            .to_string()
    };
    println!("Created {}", show(&created.day_mod));
    println!("Created {}", show(&created.input));
    println!("Registered day {date} in {}", show(&created.year_mod));
}
