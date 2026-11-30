use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::exit;

const DAY_TEMPLATE: &str = include_str!("../templates/day.rs.tmpl");
const CARGO_TEMPLATE: &str = include_str!("../templates/Cargo.toml.tmpl");
const LIB_TEMPLATE: &str = include_str!("../templates/lib.rs.tmpl");
const BUILD_TEMPLATE: &str = include_str!("../templates/build.rs.tmpl");

fn main() {
    let (year, day) = arguments();
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("scaffold lives inside the repo")
        .to_path_buf();
    let year_dir = root.join(format!("y{year}"));

    if !year_dir.exists() {
        scaffold_year(&root, &year_dir, year);
    }

    let solution = year_dir.join("solutions").join(format!("d{day}.rs"));
    if solution.exists() {
        fail(&format!("{} already exists", solution.display()));
    }
    write(
        &solution,
        &DAY_TEMPLATE
            .replace("{{year}}", &year.to_string())
            .replace("{{day_number}}", day.trim_start_matches('0'))
            .replace("{{day}}", &day),
    );

    let inputs = root.join("inputs").join(year.to_string()).join(&day);
    create_dir(&inputs);
    for name in ["input", "sample"] {
        let path = inputs.join(name);
        if !path.exists() {
            write(&path, &format!("{name}\n"));
        }
    }

    println!("scaffolded {year} day {day} at {}", solution.display());
}

fn scaffold_year(root: &Path, year_dir: &Path, year: u32) {
    create_dir(&year_dir.join("solutions"));
    let year = year.to_string();
    write(
        &year_dir.join("Cargo.toml"),
        &CARGO_TEMPLATE.replace("{{year}}", &year),
    );
    write(
        &year_dir.join("lib.rs"),
        &LIB_TEMPLATE.replace("{{year}}", &year),
    );
    write(&year_dir.join("build.rs"), BUILD_TEMPLATE);

    insert_after_last(
        &root.join("Cargo.toml"),
        |line| is_year_line(line, "y", " = "),
        &[format!("y{year} = {{path = \"./y{year}\"}}")],
    );
    insert_after_last(
        &root.join("src").join("main.rs"),
        |line| is_year_line(line, "extern crate y", ";"),
        &[format!("extern crate y{year};")],
    );

    println!("scaffolded new year crate at {}", year_dir.display());
}

fn is_year_line(line: &str, prefix: &str, suffix: &str) -> bool {
    line.strip_prefix(prefix)
        .and_then(|rest| rest.get(..4).zip(rest.get(4..)))
        .is_some_and(|(digits, rest)| {
            digits.bytes().all(|b| b.is_ascii_digit()) && rest.starts_with(suffix)
        })
}

fn insert_after_last(path: &Path, matches: impl Fn(&str) -> bool, new_lines: &[String]) {
    let contents = fs::read_to_string(path)
        .unwrap_or_else(|error| fail(&format!("{}: {error}", path.display())));
    let mut lines: Vec<String> = contents.lines().map(String::from).collect();
    let index = lines
        .iter()
        .rposition(|line| matches(line))
        .unwrap_or_else(|| fail(&format!("no year entries found in {}", path.display())));
    lines.splice(index + 1..index + 1, new_lines.iter().cloned());

    let mut updated = lines.join("\n");
    if contents.ends_with('\n') {
        updated.push('\n');
    }
    write(path, &updated);
}

fn arguments() -> (u32, String) {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.len() != 2 {
        fail("usage: scaffold <year> <day>");
    }

    let year: u32 = args[0]
        .parse()
        .ok()
        .filter(|year| (2015..=9999).contains(year))
        .unwrap_or_else(|| fail("year must be a four digit year, 2015 or later"));
    let day: u32 = args[1]
        .parse()
        .ok()
        .filter(|day| (1..=25).contains(day))
        .unwrap_or_else(|| fail("day must be between 1 and 25"));

    (year, format!("{day:02}"))
}

fn create_dir(path: &Path) {
    fs::create_dir_all(path).unwrap_or_else(|error| fail(&format!("{}: {error}", path.display())));
}

fn write(path: &Path, contents: &str) {
    fs::write(path, contents).unwrap_or_else(|error| fail(&format!("{}: {error}", path.display())));
}

fn fail(message: &str) -> ! {
    eprintln!("error: {message}");
    exit(1);
}
