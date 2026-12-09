use std::{assert_eq, collections::{HashSet, VecDeque}, dbg, io::BufRead, iter::{Peekable, once}, mem};
use itertools::{Itertools, all, any, izip};

use crate::{Input, Output, misc::{grid::Grid, progress::pretty_progress_bar, vector2::{Directions, directions}}, output};


pub const POSSIBLE_CONNECTERS: [u8; 6] = [b'|', b'-', b'F', b'7', b'L', b'J'];
/// possible dirs this cell can connect to
pub fn connections(c: u8) -> &'static [(isize, isize)] {
    match c {
        b'|' => &[isize::DIRECTIONS[3], isize::DIRECTIONS[1]],
        b'-' => &[isize::DIRECTIONS[2], isize::DIRECTIONS[0]],
        b'F'|b'f' => &isize::DIRECTIONS[..2],
        b'7' => &isize::DIRECTIONS[1..3],
        b'J'|b'j' => &isize::DIRECTIONS[2..],
        b'L'|b'l' => &[isize::DIRECTIONS[3], isize::DIRECTIONS[0]],
        b'.' => &isize::DIRECTIONS,
        _ => &[]
    }
}

pub fn print_time(c: u8) -> isize {
    match c {
        b'|' => 2,
        b'-' => 3,
        b'F'|b'f' => 5,
        b'7' => 7,
        b'L'|b'l' => 11,
        b'J'|b'j' => 13,
        _ => 0
    }
}

pub fn position_factor(x: isize, y: isize) -> isize {
    1 + y + 1000 * x
}

pub fn estimate_time(grid: &Grid) -> isize {
    let mut sum = 0;

    for (x, y, c) in grid.iter_signed() {
        sum += position_factor(x, y) * print_time(c);
    }

    sum
}

/// neighbour directions that are either empty or connect to the given cell
pub fn get_possible_neighbours(grid: &Grid, x: isize, y: isize) -> impl Iterator<Item = (isize, isize)> + '_ {
    isize::DIRECTIONS.iter().copied()
        .filter(move |(dx, dy)| grid.signed_get(x + *dx, y + *dy).is_some())
        .filter(move |(dx, dy)| {
            let possible = connections(grid.signed_get_or_default(x + dx, y + dy));
            any(possible, |dir| *dir == (-dx, -dy))
        })
}

/// neighbour directions that are not empty and connect to the given cell
pub fn get_forced_neighbours(grid: &Grid, x: isize, y: isize) -> impl Iterator<Item = (isize, isize)> + '_ {
    isize::DIRECTIONS.iter().copied()
        .filter(move |(dx, dy)| print_time(grid.signed_get_or_default(x + *dx, y + *dy)) != 0)
        .filter(move |(dx, dy)| {
            let possible = connections(grid.signed_get_or_default(x + dx, y + dy));
            any(possible, |dir| *dir == (-dx, -dy))
        })
}

/// connectors that can be placed in the spot without conflicts
pub fn get_possible_connectors(grid: &Grid, x: isize, y: isize) -> impl Iterator<Item = u8> + '_ {
    let forced = get_forced_neighbours(&grid, x, y)
        .collect::<Vec<_>>();

    POSSIBLE_CONNECTERS.iter().copied()
        .map(|c| (c, connections(c).iter().collect::<HashSet<_>>()))
        .filter(move |(_, connecting)| all(forced.iter(), |delta| connecting.contains(&delta)))
        .filter(move |(_, connecting)| all(connecting.iter(),
            |(dx, dy)| {
                let possible = connections(grid.signed_get_or_default(x + *dx, y + *dy));
                any(possible, |dir| *dir == (-dx, -dy))
            }
        ))
        .map(|(c, _)| c)
}

/// fill grid with forced connectors, returns None at an impossible situation
/// only checks from start_at and expanding on changes
pub fn fill(grid: &mut Grid, start_at: impl Iterator<Item = (isize, isize)>) -> Option<&mut Grid> {
    let mut queue = HashSet::new();
    let mut next_queue = HashSet::from_iter(start_at);

    while next_queue.len() > 0 {
        mem::swap(&mut queue, &mut next_queue);
        next_queue.clear();

        let mut grid_updated = false;
        for (x, y) in &queue {
            let possible = get_possible_neighbours(&grid, *x, *y).collect::<HashSet<_>>();
            if possible.len() <= 1 {
                return None;
            }

            let c = grid.signed_get_or_default(*x, *y);
            if c != b'.' {
                let required = connections(c).iter().collect::<HashSet<_>>();
                for (dx, dy) in isize::DIRECTIONS {
                    let nc = grid.signed_get_or_default(x + dx, y + dy);
                    if required.contains(&(dx, dy)) {
                        if connections(nc).iter()
                            .find(|(x2, y2)| *x2 == -dx && *y2 == -dy)
                            .is_none() {
                            return None;
                        }
                    } else if nc != b'.' && connections(nc).iter()
                            .find(|(x2, y2)| *x2 == -dx && *y2 == -dy)
                            .is_some() {
                        return None;
                    }
                }

                continue;
            }

            let forced = get_forced_neighbours(&grid, *x, *y).collect::<HashSet<_>>();

            if possible.len() == 2 || forced.len() == 2 {
                let c = POSSIBLE_CONNECTERS.iter().find(|c| {
                    let next = HashSet::from_iter(connections(**c).iter().copied());
                    next == possible || next == forced
                }).unwrap();

                grid.signed_set(*x, *y, *c);
                grid_updated = true;

                for (dx, dy) in connections(*c) {
                    next_queue.insert((x + dx, y + dy));
                }

                continue;
            }

            next_queue.insert((*x, *y));
        }

        if !grid_updated {
            break
        }
    }

    Some(grid)
}

pub fn solve(input: Input) -> Output {
    let mut grid = Grid::from(input
        .lines()
        .map(|line| line.unwrap())
    )?;
    dbg!(&grid);

    let cords = grid.iter_signed()
        .filter(|(_x, _y, c)| *c != b'#')
        .map(|(x, y, _)| (x, y))
        .collect::<Vec<_>>();
    fill(&mut grid, cords.iter().copied()).unwrap();

    let simple_estimate = estimate_time(&grid);
    dbg!(&grid);


    let mut filled_grid: Grid = grid.clone();


    let full_grid_size = grid.iter().filter(|(_, _, c)| *c != b'#').count();

    let mut pos = grid.iter_signed()
        .filter(|(_, _, c)| *c == b'.')
        .map(|(x, y, _)| (x, y, get_possible_connectors(&grid, x, y).collect::<Vec<_>>().into_iter().peekable()))
        .sorted_by(|a, b| a.2.len().cmp(&b.2.len()))
        .next();

    if pos.is_none() {
        return output!(simple_estimate, simple_estimate);
    };

    let mut progress = pretty_progress_bar(grid.iter().filter(|(_, _, c)| *c == b'.').count() as u64);

    let mut stack = Vec::from([(grid.clone(), pos.unwrap())]);
    'search: while stack.len() > 0 {
        let (cgrid, (x, y, connectors)) = stack.last_mut().unwrap();
        progress.set_position(progress.length().unwrap() - cgrid.iter().filter(|(_, _, c)| *c == b'.').count() as u64);

        let Some(c) = connectors.peek() else {
            stack.pop();
            if let Some((_, (_, _, connector))) = stack.last_mut() {
                connector.next();
            }
            continue;
        };

        let mut grid = cgrid.clone();
        grid.signed_set(*x, *y, *c);
        // dbg!(&grid);

        if fill(&mut grid, once((*x, *y))).is_none() {
            if let Some((_, (_, _, connector))) = stack.last_mut() {
                connector.next();
            };
            continue;
        }

        // check for small loops
        let mut visited = HashSet::new();
        let unvisited = grid.iter().filter(|(_, _, c)| print_time(*c) != 0).count();
        // while visited.len() < unvisited {
        //     let mut queue = VecDeque::from([
        //         grid.iter_signed()
        //             .filter(|(_, _, c)| print_time(*c) != 0)
        //             .map(|(x, y, _)| (x, y))
        //             .filter(|pos| !visited.contains(pos))
        //             .next().unwrap()
        //     ]);
        //     while let Some((x, y)) = queue.pop_front() {
        //         visited.insert((x, y));

        //         let open = connections(grid.signed_get_or_default(x, y)).iter()
        //             .map(|(dx, dy)| (x + *dx, y + *dy));

        //         if open.clone().all(|pos| visited.contains(&pos)) && visited.len() < unvisited {
        //             if let Some((_, (_, _, connector))) = stack.last_mut() {
        //                 connector.next();
        //             };
        //             continue 'search;
        //         }
        //         let open = open
        //             .filter(|(nx, ny)| print_time(grid.signed_get_or_default(*nx, *ny)) != 0)
        //             .filter(|pos| !visited.contains(pos));

        //         for next in open {
        //             queue.push_back(next);
        //         }
        //     }
        // }
        let mut queue = VecDeque::from([(*x, *y)]);
        while let Some((x, y)) = queue.pop_front() {
            visited.insert((x, y));

            let open = connections(grid.signed_get_or_default(x, y)).iter()
                .map(|(dx, dy)| (x + *dx, y + *dy));

            if open.clone().all(|pos| visited.contains(&pos)) && visited.len() < unvisited {
                if let Some((_, (_, _, connector))) = stack.last_mut() {
                    connector.next();
                };
                continue 'search;
            }
            let open = open
                .filter(|(nx, ny)| print_time(grid.signed_get_or_default(*nx, *ny)) != 0)
                .filter(|pos| !visited.contains(pos));

            for next in open {
                queue.push_back(next);
            }
        }


        let posses = grid.iter_signed()
            .filter(|(_, _, c)| *c == b'.')
            .map(|(x, y, _)| (x, y, get_possible_connectors(&grid, x, y).collect::<Vec<_>>().into_iter().peekable()))
            .sorted_by(|a, b| a.2.len().cmp(&b.2.len()))
            .next();

        if posses.is_none() {
            // TODO check if is a full loop
            // let mut visited = HashSet::new();
            // let mut current = Some((0, 0));
            // while let Some((x, y)) = current {
            //     visited.insert((x, y));

            //     current = connections(grid.signed_get_or_default(x, y)).iter()
            //         .map(|(dx, dy)| (x + *dx, y + *dy))
            //         .filter(|next| !visited.contains(next))
            //         .next();
            // }
            // if visited.len() < full_grid_size {
            //     if let Some((_, (_, _, connector))) = stack.last_mut() {
            //         connector.next();
            //     };
            //     continue;
            // }

            filled_grid = grid;
            break;
        };
        stack.push((grid, posses.unwrap()));
    }
    progress.finish();

    dbg!(&filled_grid);

    output!(simple_estimate, estimate_time(&filled_grid))
}


#[test]
fn test() {
    use crate::misc::test::{test_solver, test_solver_single};

    test_solver(solve, indoc::indoc! {"
        F-7
        |#|
        L-J
    "}, output!(50104, 50104));

    test_solver_single(solve, indoc::indoc! {"
        ...#..
        ......
        F...F.
        L..7..
        ......
        ...#..
    "}, 2, output!(662985));

    test_solver(solve, indoc::indoc! {"
        ..........
        .|.F..|...
        ..|....-..
        ...L.F-..J
        L...#...-.
        .....-...|
        ..7#L..|..
        |.........
        ..||..-.-.
        ..........
    "}, output!(1853455, 2663193));
}
