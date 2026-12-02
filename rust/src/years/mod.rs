use crate::aoc::Error::{InvalidSolutionReturnType, MissingSolver};
use crate::aoc::{Result, ToOptionString};

macro_rules! solutions {
    ($($year:literal => { $($day:literal => [$($part:literal),+]),+ $(,)? }),+ $(,)?) => {
        $(pub mod ${concat(y, $year)} {
            $(pub mod ${concat(d, $day)};)+
        })+

        #[allow(clippy::zero_prefixed_literal)]
        pub fn get_solver(year: u16, day: u8, part: u8) -> Result<fn(&str) -> Result<String>> {
            match (year, day, part) {
                $($($(($year, $day, $part) => Ok(|i| {
                    ${concat(y, $year)}::${concat(d, $day)}::${concat(part_, $part)}(i)
                        .to_option_string()
                        .ok_or(InvalidSolutionReturnType {})
                }),)+)+)+
                _ => Err(MissingSolver { year, day, part }),
            }
        }
    };
}

solutions! {
    2015 => {
        01 => [1, 2],
    },
    2023 => {
        01 => [1, 2],
        02 => [1, 2],
    },
    2025 => {
        01 => [1, 2],
        02 => [1, 2],
        03 => [1, 2],
        04 => [1, 2],
        05 => [1, 2],
        06 => [1, 2],
        07 => [1, 2],
        08 => [1, 2],
        09 => [1, 2],
        10 => [1, 2],
        11 => [1, 2],
        12 => [1],
    },
    2026 => {
        01 => [1, 2],
    }
}
