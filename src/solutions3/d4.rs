use std::{collections::HashSet, io::BufRead};
use crate::{Input, Output, output};

fn shortest_pattern(barcode: &str) -> usize {
    'outer: for l in 1..barcode.len() {
        let mut mask: Vec<HashSet<u8>> = vec![HashSet::new(); l];

        for (i, c) in barcode.bytes().enumerate() {
            if c == b'?' {
                continue;
            }
            mask[i % l].insert(c);

            if mask[i % l].len() > 1 {
                continue 'outer;
            }
        }
        return l
    }
    barcode.len()
}

pub fn solve(input: Input) -> Output {
    let mut shortest_sum = 0;
    let mut total_string = String::new();

    for line in input.lines() {
        let line = line?;

        shortest_sum += shortest_pattern(&line);

        total_string += &line;
    }

    output!(shortest_sum, shortest_pattern(&total_string))
}


#[test]
fn test() {
    use crate::misc::test::test_solver_single;

    test_solver_single(solve, indoc::indoc! {"
        rgbrgbrgbr
        ?rv
        o??v???y
        ??bg?v??
        ??b?????
        ???
    "}, 1, output!(16));

    test_solver_single(solve, indoc::indoc! {"
        rro??
        ?g
        ?g???
        ??r?????
        ??g?
        ??
        yy?v?o
        ???v
        b?g??
        ?y??v?or
        ????r?o
        ??
        ?????
        ?r??v?r
    "}, 2, output!(16));
}
