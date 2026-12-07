use std::{collections::{HashMap, HashSet, hash_map::Entry}, dbg, hash::Hash, io::BufRead};
use color_eyre::eyre::eyre;
use nalgebra::{Const, DMatrix, Dyn, OMatrix};

use crate::{Input, Output, output};

#[derive(Debug, Clone, Hash, PartialEq, Eq, PartialOrd)]
pub enum Pos {
    At(isize, isize),
    Rel(isize, isize, String),
    Between(String, String),
    // A is between self and B
    Opposite(String, String)
}
impl Pos {
    pub fn get_pos(&self, definitions: &HashMap<String, HashSet<Pos>>, visited: &HashSet<&Pos>, memo: &mut HashMap<Pos, Option<(isize, isize)>>) -> Option<(isize, isize)> {
        let mut visited2 = visited.clone();
        visited2.insert(self);

        // dbg!(memo.len(), definitions.len());

        if let Entry::Occupied(entry) = memo.entry(self.clone()) {
            return *entry.get();
        }

        let result = match self {
            Pos::At(x, y) => Some((*x, *y)),
            Pos::Rel(x, y, rel) => {
                let rel = definitions.get(rel)?.iter()
                    .filter(|p| !visited2.contains(*p))
                    .find_map(|p| p.get_pos(definitions, &visited2, memo))?;
                Some((rel.0 + x, rel.1 + y))
            },
            Pos::Between(a, b) => {
                let a = definitions.get(a)?.iter()
                    .filter(|p| !visited2.contains(*p))
                    .find_map(|p| p.get_pos(definitions, &visited2, memo))?;
                let b = definitions.get(b)?.iter()
                    .filter(|p| !visited2.contains(*p))
                    .find_map(|p| p.get_pos(definitions, &visited2, memo))?;
                Some(((a.0 + b.0) / 2, (a.1 + b.1) / 2))
            },
            Pos::Opposite(a, b) => {
                let a = definitions.get(a)?.iter()
                    .filter(|p| !visited2.contains(*p))
                    .find_map(|p| p.get_pos(definitions, &visited2, memo))?;
                let b = definitions.get(b)?.iter()
                    .filter(|p| !visited2.contains(*p))
                    .find_map(|p| p.get_pos(definitions, &visited2, memo))?;

                Some((a.0 - (b.0 - a.0), a.1 - (b.1 - a.1)))
            }
        };

        memo.insert(self.clone(), result);

        result
    }
}

pub fn solve(input: Input) -> Output {

    let mut posses: HashMap<String, HashSet<Pos>> = HashMap::new();
    let mut index_map = HashMap::new();


    let mut lines = 0;
    for line in input.lines() {
        let line = line?;
        lines += 1;

        let (target, rest) = line.split_once(" is ").unwrap();

        let pos = if rest.starts_with("at") {
            let (x, y) = rest[3..].split_once(",").unwrap();

            Pos::At(x.parse().unwrap(), y.parse().unwrap())
        } else if rest.starts_with("between") {
            let (a, b) = rest[8..].split_once("and").unwrap();
            let a = a.trim().to_string();
            let b = b.trim().to_string();

            let next_idx = index_map.len();
            index_map.entry(a.clone()).or_insert(next_idx);
            let next_idx = index_map.len();
            index_map.entry(b.clone()).or_insert(next_idx);

            Pos::Between(a, b)
        } else {
            let (offset, rel) = rest.split_once(" from ").unwrap();
            let (x, y) = offset.split_once(",").unwrap();
            let rel = rel.trim().to_string();

            let next_idx = index_map.len();
            index_map.entry(rel.clone()).or_insert(next_idx);

            Pos::Rel(x.parse().unwrap(), y.parse().unwrap(), rel.trim().to_string())
        };

        let targ = target.trim().to_string();

        let next_idx = index_map.len();
        index_map.entry(targ.clone()).or_insert(next_idx);

        // match &pos {
        //     Pos::Rel(x, y, rel) => {
        //         posses.entry(rel.clone())
        //             .or_default()
        //             .insert(Pos::Rel(-x, -y, targ.clone()));
        //     },
        //     Pos::Between(a, b) => {
        //         posses.entry(b.clone())
        //             .or_default()
        //             .insert(Pos::Opposite(targ.clone(), a.clone()));

        //         posses.entry(a.clone())
        //             .or_default()
        //             .insert(Pos::Opposite(targ.clone(), b.clone()));
        //     },
        //     _ => ()
        // }

        posses.entry(targ)
            .or_default()
            .insert(pos);
    }
    let mut memo = HashMap::new();

    let shovel = posses.get(&"SHOVEL".to_string()).unwrap().iter()
        .find_map(|p| p.get_pos(&posses, &HashSet::new(), &mut memo)).unwrap();

    // let x = posses.get(&"X".to_string()).unwrap().iter()
    //     .find_map(|p| p.get_pos(&posses, &HashSet::new(), &mut memo)).unwrap();


    // M p = R
    let mut m = OMatrix::<f64, Dyn, Dyn>::zeros(lines, index_map.len());
    let mut r = OMatrix::<isize, Dyn, Const<2>>::zeros(lines);

    let mut i = 0;
    for (targ, defs) in posses {
        let targ_idx = index_map[&targ];

        for def in defs {
            match def {
                Pos::At(x, y) => {
                    m[(i, targ_idx)] += 1.;

                    r[(i, 0)] = x;
                    r[(i, 1)] = y;
                },
                Pos::Rel(x, y, rel) => {
                    let rel_idx = index_map[&rel];

                    // R + d = t
                    // R - t = -d
                    // t - R = d
                    m[(i, rel_idx)] += -1.;
                    m[(i, targ_idx)] += 1.;

                    r[(i, 0)] = x;
                    r[(i, 1)] = y;
                },
                Pos::Between(a, b) => {
                    let a_idx = index_map[&a];
                    let b_idx = index_map[&b];

                    // a/2 + b/2 = t
                    // a/2 + b/2 - t = 0
                    // t - a/2 - b/2 = 0
                    m[(i, a_idx)] += -0.5;
                    m[(i, b_idx)] += -0.5;
                    m[(i, targ_idx)] = 1.;
                },
                _ => ()
            }
            i += 1;
        }
    }
    // dbg!(m.shape(), r.shape());

    let p = m.svd(true, true).solve(&r.cast(), 1e-6).map_err(|e| eyre!(e))?;
    // let p = m.qr().solve(&r.cast()).unwrap();

    let x_idx = index_map["X"];
    dbg!(p[(x_idx, 0)], p[(x_idx, 1)]);
    let x1 = p[(x_idx, 0)].round() as isize;
    let x2 = p[(x_idx, 1)].round() as isize;


    output!(format!("{},{}", shovel.0, shovel.1), format!("{},{}", x1, x2))
}


#[test]
fn test() {
    use crate::misc::test::test_solver;

    test_solver(solve, indoc::indoc! {"
        A is at 10606,13707
        B is +17,-161 from A
        C is -91,+60 from D
        E is at 10379,13888
        SHOVEL is between F and C
        F is at 9960,13817
        D is between E and B
        F is +0,-0 from X
    "}, output!("10185,13797", "9960,13817"));
}
