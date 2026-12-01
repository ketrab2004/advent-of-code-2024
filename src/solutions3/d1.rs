use std::io::BufRead;
use itertools::Itertools;

use crate::{Input, Output, output};

pub fn solve(input: Input) -> Output {

    let mut counts = [0; 999];

    for line in input.lines() {
        let id = line?.parse::<usize>()?;

        counts[id - 1] += 1;
    }

    let common_ids = counts.iter().enumerate()
        .sorted_by(|a, b| b.1.cmp(a.1))
        .map(|(i, c)| i + 1)
        .take(3);

    let uncommon_ids = counts.iter().enumerate()
        .filter(|(i, c)| c > &&0)
        .sorted_by(|a, b| a.1.cmp(b.1))
        .map(|(i, c)| i + 1)
        .take(3);

    output!(common_ids.product::<usize>(), uncommon_ids.product::<usize>())
}


#[test]
fn test() {
    use crate::misc::test::test_solver;

    test_solver(solve, indoc::indoc! {"
        57
        57
        55
        57
        76
        78
        57
        45
        43
        78
        43
        76
        43
        78
        57
        45
        57
        76
        43
        43
        76
    "}, output!(186276, 193050));
}
