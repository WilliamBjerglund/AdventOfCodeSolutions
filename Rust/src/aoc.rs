macro_rules! advent_of_code {
    (
        $(
            $year:ident => $year_number:literal {
                $(
                    $day:ident => $day_number:literal
                ),* $(,)?
            }
        ),* $(,)?
    ) => {
        $(
            pub mod $year {
                $(
                    pub mod $day {
                        pub mod part1 {
                            include!(concat!(
                                env!("CARGO_MANIFEST_DIR"),
                                "/src/",
                                stringify!($year),
                                "/",
                                stringify!($day),
                                "/part1.rs"
                            ));
                        }

                        pub mod part2 {
                            include!(concat!(
                                env!("CARGO_MANIFEST_DIR"),
                                "/src/",
                                stringify!($year),
                                "/",
                                stringify!($day),
                                "/part2.rs"
                            ));
                        }

                        const INPUT: &str = include_str!(concat!(
                            env!("CARGO_MANIFEST_DIR"),
                            "/src/",
                            stringify!($year),
                            "/",
                            stringify!($day),
                            "/input"
                        ));

                        pub fn run() {
                            let start = std::time::Instant::now();
                            let part1_answer = part1::main(INPUT);
                            let part1_duration = start.elapsed();

                            let start = std::time::Instant::now();
                            let part2_answer = part2::main(INPUT);
                            let part2_duration = start.elapsed();

                            println!(
                                "Year {}, Day {}, Part 1 ({:.2?}):\n {}",
                                $year_number,
                                $day_number,
                                part1_duration,
                                part1_answer
                            );

                            println!(
                                "Year {}, Day {}, Part 2 ({:.2?}):\n {}",
                                $year_number,
                                $day_number,
                                part2_duration,
                                part2_answer
                            );
                        }
                    }
                )*

                pub fn run(day: Option<u32>) {
                    println!("--- Advent of Code {} ---", $year_number);

                    $(
                        if day.is_none() || day == Some($day_number) {
                            $day::run();
                        }
                    )*
                }
            }
        )*

        pub fn run(year: Option<i32>, day: Option<u32>) {
            $(
                if year.is_none() || year == Some($year_number) {
                    $year::run(day);
                }
            )*
        }
    };
}

include!(concat!(env!("OUT_DIR"), "/days.rs"));
