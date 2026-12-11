use std::{collections::HashSet, dbg, io::BufRead, iter::once, num::ParseIntError, todo, vec};
use crate::{Input, Output, misc::progress::pretty_progress_bar, output};


#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Value {
    Acc,
    Lit(isize)
}
impl Value {
    pub fn from(raw: &str) -> Result<Self, ParseIntError> {
        Ok(if raw.contains("acc") {
            Self::Acc
        } else {
            Self::Lit(raw.trim().parse()?)
        })
    }

    pub fn get(&self, acc: isize) -> isize {
        match self {
            Self::Acc => acc,
            Self::Lit(v) => *v
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    Plus,
    Min
}
impl Op {
    pub fn apply(&self, vals: (Value, Value), acc: isize) -> isize {
        match self {
            Self::Plus => vals.0.get(acc) + vals.1.get(acc),
            Self::Min => vals.0.get(acc) - vals.1.get(acc)
        }
    }

    pub fn apply_reversed(&self, vals: (Value, Value), acc: isize) -> isize {
        match self {
            Self::Plus => match vals {
                (Value::Lit(v), Value::Acc) => acc - v,
                (Value::Acc, Value::Lit(v)) => acc - v,
                _ => acc
            },
            Self::Min => match vals {
                (Value::Acc, Value::Lit(v)) => acc + v,
                (Value::Lit(v), Value::Acc) => v - acc,
                _ => acc
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CondOp {
    Less,
    Great
}
impl CondOp {
    pub fn fulfilled(&self, a: isize, b: isize) -> bool {
        match self {
            Self::Great => a > b,
            Self::Less => a < b
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Instruction {
    op: Op,
    a: Value,
    b: Value,
    cond: Option<(CondOp, Value, Value)>
}
impl Instruction {
    pub fn new(op: Op, a: Value, b: Value) -> Self {
        Instruction { op, a, b, cond: None }
    }
    pub fn with_cond(op: Op, a: Value, b: Value, cond: CondOp, c: Value, d: Value) -> Self {
        Instruction { op, a, b, cond: Some((cond, c, d)) }
    }

    pub fn apply_reversed(&self, possible: &Vec<(isize, isize)>) -> Vec<(isize, isize)> {
        possible.iter().flat_map(|p| {
            let applied = (
                self.op.apply_reversed((self.a, self.b), p.0),
                self.op.apply_reversed((self.a, self.b), p.1)
            );
            let applied = (applied.0.min(applied.1), applied.0.max(applied.1));

            if let Some((cond, c, d)) = self.cond {
                // 15
                // acc = acc + 10 if acc < 10
                // 15, 5

                // 10
                // acc = acc + 10 if acc < 11
                // 0

                // a = b + d if a < c
                // [b, b - d]????

                let splitter = c.get(d.get(applied.0));
                let after_splitter = self.op.apply((self.a, self.b), splitter);
                let (low, high) = (splitter.min(after_splitter), splitter.max(after_splitter));
                let ranges_to_check = if (splitter >= applied.0 && splitter <= applied.1) || (splitter >= p.0 && splitter <= p.1) {
                    vec![
                        (p.0, low - 1),
                        (low, low),
                        (low + 1, high - 1),
                        (high, high),
                        (high + 1, p.1)
                    ]
                } else {
                    Vec::from([*p])
                };


                let mut result = Vec::new();
                for r in ranges_to_check.iter().map(|(a, b)| (*a.max(&p.0), *b.min(&p.1))) {
                    if r.0 > r.1 {
                        continue;
                    }

                    let applied = (
                        self.op.apply_reversed((self.a, self.b), r.0),
                        self.op.apply_reversed((self.a, self.b), r.1)
                    );
                    let applied = (applied.0.min(applied.1), applied.0.max(applied.1));

                    match (
                        cond.fulfilled(c.get(applied.0), d.get(applied.0)),
                        cond.fulfilled(c.get(r.0), d.get(r.0))
                    ) {
                        (true, false) => result.extend_from_slice(&[applied, r]),
                        (true, true) => result.extend_from_slice(&[applied]),
                        (false, false) => result.extend_from_slice(&[r]),
                        (false, true) => ()
                    };
                }
                return result;
            }


            Vec::from([applied])
        }).collect()
    }
}


pub fn solve(input: Input) -> Output {
    let mut acc = 2026isize;

    let mut insts = Vec::new();

    for line in input.lines() {
        let line = line?;

        let (_, form) = line.split_once("=").unwrap();

        let (a, rest) = form.split_once(" - ").or_else(|| form.split_once(" + ")).unwrap();
        let operator = form.as_bytes()[a.len() + 1];

        let (b, condition) = rest.split_once(" if ").or_else(|| Some((rest, ""))).unwrap();
        if !condition.is_empty() {
            let (c, d) = condition.split_once(" > ").or_else(|| condition.split_once(" < ")).unwrap();
            let cond = condition.as_bytes()[c.len() + 1];

            let c_val = if c.contains("acc") {
                acc
            } else {
                c.trim().parse().unwrap()
            };
            let d_val = if d.contains("acc") {
                acc
            } else {
                d.trim().parse().unwrap()
            };

            insts.push(Instruction::with_cond(match operator {
                b'-' => Op::Min,
                _ => Op::Plus
            }, Value::from(a).unwrap(), Value::from(b).unwrap(), match cond {
                b'>' => CondOp::Great,
                _ => CondOp::Less
            }, Value::from(c).unwrap(), Value::from(d).unwrap()));

            if !match cond {
                b'<' => c_val < d_val,
                b'>' => c_val > d_val,
                _ => true
            } {
                continue;
            }
        } else {
            insts.push(Instruction::new(match operator {
                b'-' => Op::Min,
                _ => Op::Plus
            }, Value::from(a).unwrap(), Value::from(b).unwrap()));
        }

        let a_val = if a.contains("acc") {
            acc
        } else {
            a.trim().parse().unwrap()
        };
        let b_val = if b.contains("acc") {
            acc
        } else {
            b.trim().parse().unwrap()
        };

        acc = match operator {
            b'+' => a_val + b_val,
            b'-' => a_val - b_val,
            _ => acc
        };
    }


    let mut possible = Vec::from([(2026, 2026)]);
    for inst in insts.iter().rev() {
        possible = inst.apply_reversed(&possible);


        possible.sort_by(|(a, _), (b, _)| a.cmp(b));
        possible.dedup();

        let mut out: Vec<(isize, isize)> = Vec::with_capacity(possible.len());
        for (a, b) in possible {
            match out.last_mut() {
                Some(last) if a <= last.1 + 1 => last.1 = last.1.max(b),
                _ => out.push((a, b)),
            }
        }
        possible = out;
    }
    let mut nums = 0;
    for (from, to) in possible {
        nums += to - from + 1;
    }

    output!(acc, nums)
}


#[test]
fn test() {
    use crate::misc::test::test_solver;

    test_solver(solve, indoc::indoc! {"
        acc = acc + 48 if acc < 460
        acc = 1538 - acc
        acc = 2109 - acc if acc > 1055
        acc = acc + 513
        acc = acc + -8 if acc > 1554
        acc = 3937 - acc
        acc = 4773 - acc if acc > 2385
        acc = acc + 1 if acc > 2380
        acc = 4765 - acc if acc < 2382
        acc = acc + -1 if acc < 2384
        acc = 4769 - acc if acc < 2385
        acc = acc + -359
    "}, output!(3545, 40));
}
