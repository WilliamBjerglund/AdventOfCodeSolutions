mod aoc;

use chrono::{Datelike, Local};
use clap::Parser;

#[derive(Parser)]
struct Args {
    #[arg(long, value_name = "YEAR")]
    year: Option<Option<i32>>,

    #[arg(long, conflicts_with = "year")]
    all: bool,
}

fn main() {
    let args = Args::parse();
    let today = Local::now().date_naive();

    if args.all {
        aoc::run(None, None);
    } else if let Some(year) = args.year {
        aoc::run(Some(year.unwrap_or(today.year())), None);
    } else if today.month() == 12 {
        aoc::run(Some(today.year()), Some(today.day()));
    } else {
        println!("It's Not december, use --year or --all.");
    }
}
