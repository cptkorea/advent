use std::fs;
use std::path::{Path, PathBuf};

use regex::Regex;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum BootstrapError {
    #[error("Invalid date {0}, expected 1-25")]
    InvalidDate(u8),
    #[error("Year module not found: {0}")]
    YearModuleMissing(PathBuf),
    #[error("define_advent_registry! not found in year module")]
    RegistryMissing,
    #[error("Day {date} is already registered for {year}")]
    AlreadyRegistered { date: u8, year: u32 },
    #[error("Day directory already exists: {0}")]
    DayExists(PathBuf),
    #[error("Input file already exists: {0}")]
    InputExists(PathBuf),
    #[error("{0}")]
    Io(#[from] std::io::Error),
}

#[derive(Debug)]
pub struct Scaffolded {
    pub day_mod: PathBuf,
    pub input: PathBuf,
    pub year_mod: PathBuf,
}

/// Create `solutions/src/y{year}/day{date}` and register it.
///
/// `solutions_src` is the `solutions/src` directory. Nothing is written if the day is already
/// registered or either target path already exists.
pub fn scaffold(solutions_src: &Path, year: u32, date: u8) -> Result<Scaffolded, BootstrapError> {
    if !(1..=25).contains(&date) {
        return Err(BootstrapError::InvalidDate(date));
    }

    let year_dir = solutions_src.join(format!("y{year}"));
    let year_mod_path = year_dir.join("mod.rs");
    if !year_mod_path.is_file() {
        return Err(BootstrapError::YearModuleMissing(year_mod_path));
    }

    let day_dir = year_dir.join(format!("day{date}"));
    let day_mod = day_dir.join("mod.rs");
    let input_path = year_dir.join("inputs").join(format!("day{date}.txt"));

    let year_mod = fs::read_to_string(&year_mod_path)?;
    let updated = rewrite_registry(&year_mod, date).map_err(|err| match err {
        BootstrapError::AlreadyRegistered { date, .. } => {
            BootstrapError::AlreadyRegistered { date, year }
        }
        other => other,
    })?;

    if day_dir.exists() {
        return Err(BootstrapError::DayExists(day_dir));
    }
    if input_path.exists() {
        return Err(BootstrapError::InputExists(input_path));
    }

    if let Some(parent) = input_path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&input_path, "")?;
    fs::create_dir(&day_dir)?;
    fs::write(&day_mod, day_stub(date))?;
    fs::write(&year_mod_path, updated)?;

    Ok(Scaffolded {
        day_mod,
        input: input_path,
        year_mod: year_mod_path,
    })
}

fn day_stub(date: u8) -> String {
    format!(
        "\
use crate::{{AdventError, AdventProblem}};

pub struct Day{date};

impl AdventProblem for Day{date} {{
    type Answer = u64;

    fn run_part_1(&self, _lines: Vec<String>) -> Result<Self::Answer, AdventError> {{
        Ok(0)
    }}

    fn run_part_2(&self, _lines: Vec<String>) -> Result<Self::Answer, AdventError> {{
        Ok(0)
    }}
}}
"
    )
}

fn rewrite_registry(year_mod: &str, date: u8) -> Result<String, BootstrapError> {
    let registry = Regex::new(r"(?s)advent_common::define_advent_registry!\((.*?)\);").unwrap();
    let digits = Regex::new(r"\d+").unwrap();

    let Some(found) = registry.captures(year_mod) else {
        return Err(BootstrapError::RegistryMissing);
    };
    let body = found.get(1).unwrap().as_str();
    let mut days: Vec<u32> = digits
        .find_iter(body)
        .map(|m| m.as_str().parse().expect("registry day is an integer"))
        .collect();

    if days.contains(&u32::from(date)) {
        return Err(BootstrapError::AlreadyRegistered { date, year: 0 });
    }
    days.push(u32::from(date));
    days.sort_unstable();

    let replacement = format!(
        "advent_common::define_advent_registry!({});",
        days.iter()
            .map(|day| day.to_string())
            .collect::<Vec<_>>()
            .join(", ")
    );
    let whole = found.get(0).unwrap();
    let mut updated = String::with_capacity(year_mod.len() + replacement.len());
    updated.push_str(&year_mod[..whole.start()]);
    updated.push_str(&replacement);
    updated.push_str(&year_mod[whole.end()..]);
    Ok(updated)
}
