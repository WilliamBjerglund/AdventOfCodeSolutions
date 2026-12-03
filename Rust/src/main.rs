mod aoc;

use chrono::{Datelike, Local};
use clap::Parser;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::Path;

#[derive(Parser)]
struct Args {
    #[arg(long, value_name = "YEAR")]
    year: Option<Option<i32>>,

    #[arg(long, conflicts_with = "year")]
    all: bool,
}

fn setup_day(year: i32, day: u32) -> io::Result<bool> {
    let day_folder = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("src/y{year}/day{day}"));

    fs::create_dir_all(&day_folder)?;

    let template = "pub fn main(input: &str) -> u64 {\n  0\n}\n";
    let files = [
        ("part1.rs", template),
        ("part2.rs", template),
        ("input", ""),
    ];
    let mut created = false;

    for (name, contents) in files.iter() {
        match File::create_new(day_folder.join(name)) {
            Ok(mut file) => {
                file.write_all(contents.as_bytes())?;
                created = true;
            }
            Err(err) if err.kind() == io::ErrorKind::AlreadyExists => {}
            Err(err) => return Err(err),
        }
    }

    let input_path = day_folder.join("input");
    if fs::metadata(&input_path)?.len() == 0 {
        let cookie_path = Path::new(env!("CARGO_MANIFEST_DIR")).join(".cookie");
        let cookie = fs::read_to_string(cookie_path)?;
        let url = format!("https://adventofcode.com/{year}/day/{day}/input");

        println!("Downloading input for year {year}, day {day} from {url}");

        let input = ureq::get(&url)
            .header("Cookie", format!("session={}", cookie.trim()))
            .call()
            .map_err(io::Error::other)?
            .body_mut()
            .read_to_string()
            .map_err(io::Error::other)?;

        fs::write(&input_path, input)?;
        created = true;
    }

    Ok(created)
}

fn main() -> io::Result<()> {
    let args = Args::parse();
    let today = Local::now().date_naive();

    if args.all {
        aoc::run(None, None);
    } else if let Some(year) = args.year {
        aoc::run(Some(year.unwrap_or(today.year())), None);
    } else if today.month() == 12 {
        let year = today.year();
        let day = today.day();

        if setup_day(year, day)? {
            println!("Prepared src/y{year}/day{day}/.");
        } else {
            aoc::run(Some(year), Some(day));
        }
    }

    Ok(())
}
