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
                            let part1_answer = part1::main(INPUT);
                            let part2_answer = part2::main(INPUT);

                            println!(
                                "Year {}, Day {}, Part 1:\n {}",
                                $year_number,
                                $day_number,
                                part1_answer
                            );

                            println!(
                                "Year {}, Day {}, Part 2:\n {}",
                                $year_number,
                                $day_number,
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

advent_of_code!(
    y2016 => 2016 {
        day1 => 1,
        day2 => 2,
        day3 => 3,
        day4 => 4,
        day5 => 5,
        day6 => 6,
        day7 => 7,
        day8 => 8,
        day9 => 9,
        day10 => 10,
        day11 => 11,
        day12 => 12,
    },
    y2026 => 2026 {
        day1 => 1,
        day2 => 2,
    }
);
