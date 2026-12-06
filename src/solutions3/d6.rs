use std::{collections::{HashMap, HashSet, VecDeque, hash_map::Entry}, eprintln, io::BufRead, panic};
use crate::{Input, Output, misc::{option::OptionExt, vector2::directions}, output};


/// Given C, N and grid graph, find perpendicular neigbours 1 and diagonals 2.
/// 1 -- 2
/// |    |
/// C -- N
/// |    |
/// 1 -- 2
pub fn find_perps<'a>(grid: &'a HashMap<i32, HashSet<i32>>, center: i32, neighbour: i32) -> impl Iterator<Item = (&'a i32, &'a i32)>  {
    grid[&center].iter()
        .filter(move |k| **k != neighbour)
        .filter_map(move |k| {
            let inter = grid[k].intersection(&grid[&neighbour]).filter(|n| **n != center).next();
            if let Some(val) = inter {
                Some((k, val))
            } else {
                None
            }
        })
}

pub fn find_coords(graph: &HashMap<i32, HashSet<i32>>, known_posses: &HashMap<i32, (isize, isize)>) -> HashMap<i32, (isize, isize)> {

    let dirs = directions::<isize>();

    let possible_layouts = (0..dirs.len()).map(|dir| (dir, 1isize))
    .chain((0..dirs.len()).map(|dir| (dir, -1isize)));

    'layout: for (main_axis_idx, rot_sign) in possible_layouts {
        let (mx, my) = dirs[main_axis_idx];
        let (sx, sy) = dirs[(main_axis_idx as isize + rot_sign).rem_euclid(dirs.len() as isize) as usize];

        let mut known = known_posses.clone();

        let first = *known.keys().next().unwrap();
        let (fx, fy) = known[&first];

        let first_child = graph[&first].iter().next().unwrap();
        known.insert(*first_child, (fx + mx, fy + my));


        // build axis
        let (second_child, diag_child) = find_perps(graph, first, *first_child)
            .next().unwrap();

        known.insert(*second_child, (fx + sx, fy + sy));
        known.insert(*diag_child, (fx + mx + sx, fy + my + sy));


        // extend axis
        let mut visited = HashSet::from([first, *first_child, *second_child, *diag_child]);
        let mut unknown_queue = graph[&first].iter().copied().collect::<VecDeque<_>>();
        let mut in_queue = unknown_queue.iter().copied().collect::<HashSet<_>>();
        while unknown_queue.len() > 0 {
            let unknown = unknown_queue.pop_front().unwrap();

            for child in graph[&unknown].iter() {
                if !visited.contains(child) && !in_queue.contains(child) {
                    in_queue.insert(*child);
                    unknown_queue.push_back(*child);
                }
            }
            if visited.contains(&unknown) {
                continue;
            }


            let known_children = graph[&unknown].iter().filter(|k| known.contains_key(*k)).collect::<HashSet<_>>();
            let (first_child, second_child, diag_child, firster_child) = known_children.iter()
                .find_map(|first_child| {
                    // find second and diag children
                    find_perps(graph, unknown, **first_child)
                        .filter(|(_, d)| known.contains_key(*d))
                        .find_map(|(second_child, diag_child)| {
                            // find child behind first child
                            find_perps(graph, **first_child, *diag_child)
                                .filter(|(f, _)| known.contains_key(*f) && **f != unknown)
                                .map(|(firster_child, _)| (first_child, second_child, diag_child, firster_child))
                                .next()
                        })
                }).unwrap();

            // OOOOO
            // Of1?O
            // O_d2O
            // OOOOO

            let (fx, fy) = known[first_child];
            let (ex, ey) = known[firster_child];
            let x1 = fx - ex;
            let y1 = fy - ey;

            let unknown_pos = (fx + x1, fy + y1);
            match known.entry(unknown) {
                Entry::Occupied(pos) => if *pos.get() != unknown_pos {
                    eprintln!("Mismatch: {} is at {}, {} not {}, {}!", unknown, pos.get().0, pos.get().1, unknown_pos.0, unknown_pos.1);
                    continue 'layout
                },
                Entry::Vacant(entry) => { entry.insert(unknown_pos); }
            }
            visited.insert(unknown);

            let (dx, dy) = known[diag_child];
            let x2 = dx - fx;
            let y2 = dy - fy;

            let second_pos = (fx + x1 + x2, fy + y1 + y2);
            match known.entry(*second_child) {
                Entry::Occupied(pos) => if *pos.get() != second_pos {
                    eprintln!("Mismatch: {} is at {}, {} not {}, {}!", unknown, pos.get().0, pos.get().1, unknown_pos.0, unknown_pos.1);
                    continue 'layout
                },
                Entry::Vacant(entry) => { entry.insert(second_pos); }
            }
        }
        return known;
    }

    panic!("No matching axis found...")
}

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
    let min_disted = max_dist.iter().min_by_key(|(_, v)| **v).unwrap().0;


    let known_posses = HashMap::from([
        (1, (47, 30)),
        (2, (29, 59)),
        (3, (56, 35))
    ]);
    let coords = find_coords(&graph, &known_posses);
    let target = coords[&2026];

    output!(**min_disted, format!("{},{}", target.0, target.1))
}


#[test]
fn test() {
    use crate::misc::test::test_solver_single;

    test_solver_single(solve, indoc::indoc! {"
        7-8
        6-9,8
        1-4,6
        5-7,6,2
        9-2,4
        3-1
        8-3
    "}, 1, output!(6));
}
