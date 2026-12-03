use std::{env, fs, io, path::Path};

fn read_folder_numbers(folder: &Path, prefix: &str) -> io::Result<Vec<u32>> {
    let mut numbers = Vec::new();

    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        if !entry.file_type()?.is_dir() {
            continue;
        }

        let folder_name = entry.file_name();
        let folder_name = folder_name.to_string_lossy();

        if let Some(number_text) = folder_name.strip_prefix(prefix)
            && let Ok(number) = number_text.parse::<u32>()
            && folder_name == format!("{prefix}{number}")
        {
            numbers.push(number);
        }
    }

    numbers.sort_unstable();
    Ok(numbers)
}

#[rustfmt::skip]
fn main() -> io::Result<()> {
    println!("cargo::rerun-if-changed=src");

    let src = Path::new("src");
    let mut days = String::from("advent_of_code!(\n");

    for year_number in read_folder_numbers(src, "y")? {
        let year_folder = src.join(format!("y{year_number}"));
        days.push_str(&format!("y{year_number} => {year_number} {{\n"));

        for day_number in read_folder_numbers(&year_folder, "day")? {
            let day_folder = year_folder.join(format!("day{day_number}"));
            if ["part1.rs", "part2.rs", "input"]
                .iter()
                .all(|file| day_folder.join(file).is_file())
            {
                days.push_str(&format!("day{day_number} => {day_number},\n"));
            }
        }

        days.push_str("},\n");
    }

    days.push_str(");\n");

    let output_folder = env::var("OUT_DIR").expect("Cargo makes OUT_DIR so it should be set already");
    fs::write(Path::new(&output_folder).join("days.rs"), days)
}
