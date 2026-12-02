use std::{dbg, io::BufRead};
use crate::{Input, Output, output};

pub fn solve(input: Input) -> Output {
    let pattern = "roygbv";
    let mut counts: Vec<usize> = vec![0; pattern.len()];

    let mut pos = 0;
    for line in input.lines() {
        let line = line?;

        for inst in line.chars() {
            let depth = pattern.find(inst).unwrap() as isize;

            let pattern_pos = pos % pattern.len() as isize;

            if depth <= pattern_pos {
                pos += pattern.len() as isize;
            }
            pos += depth - pattern_pos;

            counts[depth as usize] += 1
        }
    }

    let mut sim_pos = 0;
    let mut program = String::new();
    while counts.iter().any(|&x| x > 0) {
        let pattern_pos = sim_pos % pattern.len() as isize;

        if let Some((idx, _)) = counts.iter().enumerate()
                .rev().skip(pattern.len() - pattern_pos as usize - 1)
                .find(|(_, &x)| x > 0) {
            counts[idx] -= 1;
            sim_pos += idx as isize - pattern_pos + pattern.len() as isize;
            program.push(pattern.as_bytes()[idx as usize] as char);
            continue;
        }

        let (idx, _) = counts.iter().enumerate().rev().find(|(_, &x)| x > 0).unwrap();
        counts[idx] -= 1;
        sim_pos += idx as isize - pattern_pos;
        program.push(pattern.as_bytes()[idx as usize] as char);
    }
    dbg!(program);

    output!(pos, sim_pos)
}


#[test]
fn test() {
    use crate::misc::test::test_solver_single;

    test_solver_single(solve, indoc::indoc! {"
        roygbv
    "}, 1, output!(11));

    test_solver_single(solve, indoc::indoc! {"
        vbgyor
    "}, 1, output!(30));

    test_solver_single(solve, indoc::indoc! {"
        vvvvvv
    "}, 1, output!(35));


    test_solver_single(solve, indoc::indoc! {"
        rybryb
    "}, 2, output!(-1, 32));

    test_solver_single(solve, indoc::indoc! {"
        vrvbvg
    "}, 2, output!(-1, 33));

    test_solver_single(solve, indoc::indoc! {"
        groovyyoyo
    "}, 2, output!(-1, 55));

    test_solver_single(solve, indoc::indoc! {"
        roygbvroygbvroygbv
    "}, 2, output!(-1, 103));
}
