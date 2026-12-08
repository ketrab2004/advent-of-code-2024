use std::io::BufRead;
use crate::{Input, Output, output};


pub fn char_at_pos(pattern: &str, pos: isize) -> char {
    if pos < pattern.len() as isize {
        return pattern.as_bytes()[pos as usize] as char;
    }

    let rel = pos - pattern.len() as isize;

    // (k(k-1))/2
    let repetition = (((8 * rel + 1).isqrt() - 1) / 2) + 1;
    let col = rel - (repetition * (repetition - 1)) / 2;

    char_at_pos(pattern, repetition + repetition - col - 2)
}

pub fn solve(input: Input) -> Output {
    let mut pattern = "1234".to_string();
    let mut start = 0;
    let mut len = 16;

    for line in input.lines() {
        let line = line?;

        let (name, val) = line.split_once(":").unwrap();

        match name.trim().to_lowercase().as_str() {
            "seed" => { pattern = val.trim().to_string(); },
            "password start" => { start = val.trim().parse().unwrap(); },
            "password length" => { len = val.trim().parse().unwrap(); },
            _ => {}
        }
    }

    let mut password = pattern.to_string();

    let mut i = 1;
    while password.len() < start + len {
        password.push_str(&password[i-1..i+i-1].chars().rev().collect::<String>());

        i += 1;
    }

    let password = &password[start-1..start + len - 1];


    let start2 = start + 100000000000000;
    let password2 = (start2-1..start2 + len - 1).map(|pos| char_at_pos(&pattern, pos as isize)).collect::<String>();


    output!(password, password2)
}


#[test]
fn test() {
    use crate::misc::test::test_solver;

    assert_eq!(char_at_pos("abcde", 4), 'e');
    assert_eq!(char_at_pos("abcde", 5), 'a');
    assert_eq!(char_at_pos("abcde", 6), 'c');
    assert_eq!(char_at_pos("abcde", 7), 'b');

    test_solver(solve, indoc::indoc! {"
        Seed: abcde
        Password start: 60
        Password length: 8
    "}, output!("dceacbed", "edebcaac"));
}
