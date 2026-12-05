use std::{collections::{HashSet, VecDeque}, io::BufRead, iter::once};
use crate::{Input, Output, output};


#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Button {
    Num(u8),
    Mult(u8),
    Div(u8),
    Rep(u8, u8),
    Oct,
    Bksp,
    None
}
impl Button {
    pub fn from_str(text: &[u8]) -> Self {
        match text.to_ascii_lowercase().as_slice() {
            b"oct" => Button::Oct,
            b"bksp" => Button::Bksp,
            content => match content.len() {
                4 => Button::Rep(content[0] - b'0', content[3] - b'0'),
                2 => if content[0] == b'/' {
                    Button::Div(content[1] - b'0')
                } else {
                    Button::Mult(content[1] - b'0')
                },
                _ => Button::Num(content[0] - b'0')
            }
        }
    }
}


#[derive(Debug, Clone)]
pub struct State {
    displayed_value: Vec<u8>
}
impl State {
    pub fn new() -> Self {
        State {
            displayed_value: vec![b'0']
        }
    }

    pub fn to_num(&self) -> i32 {
        String::from_utf8_lossy(&self.displayed_value).parse().unwrap()
    }

    pub fn press_button(&mut self, button: Button) -> &mut Self {
        match button {
            Button::Num(num) => self.displayed_value.extend(num.to_string().as_bytes()),
            Button::Mult(num) => self.displayed_value = (self.to_num() * num as i32).to_string().as_bytes().to_vec(),
            Button::Div(num) => self.displayed_value = (self.to_num() / num as i32).to_string().as_bytes().to_vec(),
            Button::Rep(a, b) => self.displayed_value.iter_mut().for_each(|f| if *f - b'0' == a { *f = b + b'0' }),
            Button::Bksp => { self.displayed_value.pop(); }
            Button::Oct => {
                let mut num = self.to_num();
                self.displayed_value.clear();

                loop {
                    let rem = num % 8;
                    num /= 8;
                    self.displayed_value.push(rem as u8 + b'0');

                    if num <= 0 {
                        break
                    }
                }

                self.displayed_value.reverse();
            },
            Button::None => {}
        }


        if self.displayed_value.len() <= 0 {
            self.displayed_value.push(b'0');
        }

        self
    }
}


pub fn solve(input: Input) -> Output {
    let mut buttons = Vec::new();

    for line in input.lines() {
        let line = line?;
        for button in line.split_inclusive("]") {
            let bbutton = button.trim().as_bytes();

            if bbutton.len() > 2 {
                buttons.push(Button::from_str(&bbutton[1..bbutton.len() - 1]))
            }
        }
    }

    let mut found = HashSet::new();
    for a in &buttons {
        let mut state = State::new();
        state.press_button(*a);

        for b in buttons.iter().chain(once(&Button::None)) {
            let mut state2 = state.clone();
            state2.press_button(*b);

            for c in buttons.iter().chain(once(&Button::None)) {
                found.insert(state2.clone().press_button(*c).to_num());
            }
        }
    }
    let sum = found.iter().copied().sum::<i32>();


    let mut found2 = HashSet::new();
    let mut stack = VecDeque::from([State::new()]);
    while stack.len() > 0 {
        let cur = stack.pop_front().unwrap();

        for button in &buttons {
            let mut stat = cur.clone();
            stat.press_button(*button);
            let num = stat.to_num();

            if stat.displayed_value.len() <= 4 && !found2.contains(&num) {
                found2.insert(num);

                stack.push_back(stat);
            }
        }
    }
    let sum2 = found2.iter().copied().sum::<i32>();


    output!(sum, sum2)
}


#[test]
fn test() {
    use crate::misc::test::test_solver;

    // thanks ai
    let buttons: Vec<(i32, &[Button])> = vec![
        (1,   &[Button::Num(9), Button::Oct, Button::Bksp]),
        (2,   &[Button::Num(9), Button::Div(2), Button::Div(2)]),
        (4,   &[Button::Num(9), Button::Div(2)]),
        (5,   &[Button::Num(9), Button::Oct, Button::Div(2)]),
        (8,   &[Button::Num(9), Button::Mult(9), Button::Bksp]),
        (9,   &[Button::Num(9)]),
        (11,  &[Button::Num(9), Button::Oct]),
        (13,  &[Button::Num(9), Button::Oct, Button::Oct]),
        (36,  &[Button::Num(9), Button::Div(2), Button::Mult(9)]),
        (40,  &[Button::Num(9), Button::Mult(9), Button::Div(2)]),
        (49,  &[Button::Num(9), Button::Num(9), Button::Div(2)]),
        (81,  &[Button::Num(9), Button::Mult(9)]),
        (89,  &[Button::Num(9), Button::Mult(9), Button::Rep(1, 9)]),
        (99,  &[Button::Num(9), Button::Num(9)]),
        (119, &[Button::Num(9), Button::Oct, Button::Num(9)]),
        (121, &[Button::Num(9), Button::Mult(9), Button::Oct]),
        (143, &[Button::Num(9), Button::Num(9), Button::Oct]),
        (729, &[Button::Num(9), Button::Mult(9), Button::Mult(9)]),
        (819, &[Button::Num(9), Button::Mult(9), Button::Num(9)]),
        (891, &[Button::Num(9), Button::Num(9), Button::Mult(9)]),
        (999, &[Button::Num(9), Button::Num(9), Button::Num(9)]),
        (81, &[Button::Oct, Button::Rep(0, 9), Button::Mult(9)])
    ];

    for (target, presses) in buttons {
        let mut state = State::new();

        for press in presses {
            state.press_button(*press);
        }

        assert_eq!(state.to_num(), target, "Button presses should end up with {}", target);
    }


    test_solver(solve, indoc::indoc! {"
        [9] [*9] [/2] [1->9] [oct] [bksp]
    "}, output!(4268, 35332647));
}
