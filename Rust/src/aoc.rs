macro_rules! advent_of_code {
    (
        $(
            $year:ident => $year_number:literal {
                $(
                    $day:ident => $day_number:literal [$run:literal]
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

                pub fn run() {
                    println!("--- Advent of Code {} ---", $year_number);

                    $(
                        // Only execute the day if the toggle is set to true
                        if $run {
                            $day::run();
                        }
                    )*
                }
            }
        )*

        pub fn run() {
            $(
                $year::run();
            )*
        }
    };
}

// Turns days on or off
advent_of_code!(
    y2016 => 2016 {
        day1 => 1 [false],
        day2 => 2 [false],
        day3 => 3 [false],
        day4 => 4 [false],
        day5 => 5 [false],
        day6 => 6 [false],
        day7 => 7 [false],
        day8 => 8 [false],
        day9 => 9 [false],
        day10 => 10 [false],
        day11 => 11 [false],
        day12 => 12 [false],
    },
    y2026 => 2026 {
        day1 => 1 [false],
        day2 => 2 [true],
    }
);
