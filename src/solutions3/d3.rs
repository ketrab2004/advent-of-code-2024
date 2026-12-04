use std::io::BufRead;
use crate::{Input, Output, misc::grid::Grid, output};

pub fn solve(input: Input) -> Output {
    let grid = Grid::from(input
        .lines()
        .map(|line| line.unwrap())
    )?;

    let mut squares = 0;
    let mut rotated_squares = 0;

    let (w, h) = grid.get_size_signed();
    for (x, y, cell) in grid.iter_signed() {
        if cell != b'#' {
            continue;
        }

        for size in 1..w.max(h) {
            if grid.signed_get_or_default(x + size, y) == b'#'
                && grid.signed_get_or_default(x, y + size) == b'#'
                && grid.signed_get_or_default(x + size, y + size) == b'#' {
                squares += 1;
                rotated_squares += 1;
            }

            for offset in 1..size {
                if grid.signed_get_or_default(x + size - offset, y + offset) == b'#'
                    && grid.signed_get_or_default(x - offset, y + size - offset) == b'#'
                    && grid.signed_get_or_default(x + size - (offset * 2), y + size) == b'#' {
                    rotated_squares += 1;
                }
            }
        }
    }

    output!(squares, rotated_squares)
}


#[test]
fn test() {
    use crate::misc::test::test_solver;

    test_solver(solve, indoc::indoc! {"
        .#...
        ....#
        .....
        #....
        ...#.
    "}, output!(0, 1));

    test_solver(solve, indoc::indoc! {"
        #..#..#
        .......
        .......
        #..#..#
        .......
        .......
        #..#..#
    "}, output!(5, 6));
}
