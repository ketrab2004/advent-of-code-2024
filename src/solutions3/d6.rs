use std::{collections::{HashMap, HashSet, VecDeque, hash_map::Entry}, dbg, io::BufRead, println, writeln};
use itertools::Itertools;

use crate::{Input, Output, misc::option::OptionExt, output};

pub fn solve(input: Input) -> Output {

    let mut graph = HashMap::new();

    for line in input.lines() {
        let line = line?;

        let (parent, rest) = line.split_once("-").unwrap_or_err()?;
        let parent = parent.parse::<i32>()?;

        let set = graph.entry(parent).or_insert_with(|| HashSet::new());

        for child in rest.split(",") {
            set.insert(child.parse()?);
        }

        for child in rest.split(",") {
            let set = graph.entry(child.parse()?).or_insert_with(|| HashSet::new());

            set.insert(parent);
        }
    }

    let mut max_dist = HashMap::new();
    for (parent, children) in &graph {
        let mut stack = VecDeque::from_iter(children.iter().map(|v| (*v, 1)));
        let mut visited = HashMap::from([(parent, 0)]);

        while stack.len() > 0 {
            let (cur, dist) = stack.pop_front().unwrap();

            for child in &graph[&cur] {
                let entry = visited.entry(child);

                match entry {
                    Entry::Occupied(_) => {},
                    Entry::Vacant(entry) => {
                        entry.insert(dist + 1);

                        stack.push_back((*child, dist + 1));
                    }
                }
            }
        }

        max_dist.insert(parent, visited.iter().map(|(k, v)| (**k, *v)).max_by_key(|(_, a)| *a).unwrap().1);
    }

    // dbg!(graph.iter().map(|(k, v)| (k, v.len())).sorted_by(|(_, v), (_, v2)| v.cmp(v2)));

    // println!("digraph {{
    // splines=polyline;
    // ");
    // for (parent, children) in graph {
    //     for child in children {
    //         println!("n{} -> n{}", parent, child);

    //     }
    // }
    // println!("}}");

    let min_disted = max_dist.iter().min_by_key(|(k, v)| **v).unwrap().0;

    output!(**min_disted)
}


#[test]
fn test() {
    use crate::misc::test::test_solver;

    test_solver(solve, indoc::indoc! {"
        7-8
        6-9,8
        1-4,6
        5-7,6,2
        9-2,4
        3-1
        8-3
    "}, output!(6));
}
