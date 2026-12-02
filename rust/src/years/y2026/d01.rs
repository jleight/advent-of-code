use crate::aoc::{FailedToParseInputSnafu, Result};
use itertools::Itertools;
use snafu::ResultExt;
use std::cmp::Ordering;

pub fn part_1(input: &str) -> Result<u64> {
    solve(input, |(_, ca), (_, cb)| cb.cmp(ca))
}

pub fn part_2(input: &str) -> Result<u64> {
    solve(input, |(_, ca), (_, cb)| ca.cmp(cb))
}

fn solve(input: &str, sort: impl FnMut(&(&str, usize), &(&str, usize)) -> Ordering) -> Result<u64> {
    input
        .lines()
        .counts()
        .into_iter()
        .sorted_by(sort)
        .take(3)
        .map(|(line, _)| {
            line.parse::<u64>()
                .context(FailedToParseInputSnafu {
                    expected: "a number",
                    got: line,
                })
        })
        .product()
}

#[cfg(test)]
mod tests {
    use super::{part_1, part_2};
    use crate::aoc::{Result, assert_solution};

    const YEAR: u16 = 2026;
    const DAY: u8 = 1;

    #[test]
    fn part_1_sample() -> Result<()> {
        assert_solution!(part_1, "sample");
        Ok(())
    }

    #[test]
    fn part_1_full() -> Result<()> {
        assert_solution!(part_1, "full");
        Ok(())
    }

    #[test]
    fn part_2_sample() -> Result<()> {
        assert_solution!(part_2, "sample");
        Ok(())
    }

    #[test]
    fn part_2_full() -> Result<()> {
        assert_solution!(part_2, "full");
        Ok(())
    }
}
