use std::{assert_eq, collections::{HashSet, VecDeque}, dbg, io::BufRead, iter::once};
use itertools::{Itertools, any, izip};

use crate::{Input, Output, misc::grid::Grid, output, misc::vector2::Directions, misc::progress::pretty_progress_bar};


pub const POSSIBLE_CONNECTERS: [u8; 6] = [b'|', b'-', b'F', b'7', b'L', b'J'];
pub fn possible_connections(c: u8) -> &'static [(isize, isize)] {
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

pub fn get_possible_neighbours(grid: &Grid, x: isize, y: isize) -> impl Iterator<Item = (isize, isize)> + '_ {
    isize::DIRECTIONS.iter().copied()
        .filter(move |(dx, dy)| grid.signed_get(x + *dx, y + *dy).is_some())
        .filter(move |(dx, dy)| {
            let possible = possible_connections(grid.signed_get_or_default(x + dx, y + dy));
            any(possible, |dir| *dir == (-dx, -dy))
        })
}

pub fn get_forced_neighbours(grid: &Grid, x: isize, y: isize) -> impl Iterator<Item = (isize, isize)> + '_ {
    isize::DIRECTIONS.iter().copied()
        .filter(move |(dx, dy)| print_time(grid.signed_get_or_default(x + *dx, y + *dy)) != 0)
        .filter(move |(dx, dy)| {
            let possible = possible_connections(grid.signed_get_or_default(x + dx, y + dy));
            any(possible, |dir| *dir == (-dx, -dy))
        })
}

pub fn solve(input: Input) -> Output {
    let mut grid = Grid::from(input
        .lines()
        .map(|line| line.unwrap())
    )?;

    let mut queue = VecDeque::new();
    let mut next_queue = VecDeque::from_iter(grid.iter_signed()
        .filter(|(_x, _y, c)| *c != b'#')
        .map(|(x, y, _)| (x, y)));

    while next_queue.len() > 0 {
        let temp = queue;
        queue = next_queue;

        next_queue = temp;
        next_queue.clear();

        let mut grid_updated = false;
        while queue.len() > 0 {
            let (x, y) = queue.pop_front().unwrap();

            if grid.signed_get_or_default(x, y) != b'.' {
                continue;
            }

            let possible = get_possible_neighbours(&grid, x, y).collect::<HashSet<_>>();
            let forced = get_forced_neighbours(&grid, x, y).collect::<HashSet<_>>();

            if possible.len() == 2 || forced.len() == 2 {
                let c = POSSIBLE_CONNECTERS.iter().find(|c| {
                    let next = HashSet::from_iter(possible_connections(**c).iter().copied());
                    next == possible || next == forced
                }).unwrap();

                grid.signed_set(x, y, *c);
                grid_updated = true;

                for (dx, dy) in possible_connections(*c) {
                    next_queue.push_back((x + dx, y + dy));
                }

                continue;
            }

            next_queue.push_back((x, y));
        }

        if !grid_updated {
            break
        }
    }

    let simple_estimate = estimate_time(&grid);


    let target_size = grid.iter_signed().filter(|(_, _, c)| *c != b'#').count();
    let progress = pretty_progress_bar(target_size as u64);

    let (sx, sy, _) = grid.iter_signed().find(|(_, _, c)| print_time(*c) != 0).unwrap();
    let mut stack = Vec::from([(sx, sy, 0)]);
    let mut visited = HashSet::new();
    while stack.len() > 0 {
        progress.set_position(stack.len() as u64);

        let (x, y, _) = stack.last().unwrap();
        if visited.len() == target_size && get_possible_neighbours(&grid, *x, *y).contains(&(sx - x, sy - y)) {
            break;
        }

        let (x, y, chosen) = stack.pop().unwrap();
        visited.remove(&(x, y));


        let possible = get_possible_neighbours(&grid, x, y)
            .filter(|(dx, dy)| !visited.contains(&(x + *dx, y + *dy)))
            .filter(|(dx, dy)|
                possible_connections(grid.signed_get_or_default(x, y)).iter()
                    .find(|(dx2, dy2)| dx2 == dx && dy2 == dy).is_some()
            ).collect::<Vec<_>>();

        // dbg!(x, y, chosen, possible.len(), &possible);

        if chosen >= possible.len() {
            continue;
        }
        stack.push((x, y, chosen + 1));
        visited.insert((x, y));

        let (dx, dy) = possible[chosen];
        let nx = x + dx;
        let ny = y + dy;

        stack.push((nx, ny, 0));
        visited.insert((nx, ny));
    }
    progress.finish();

    dbg!(target_size, stack.len(), visited.len());

    for ((px, py, _), (x, y, _), (nx, ny, _)) in izip!(
        stack.iter(),
        stack[1..].iter(),
        stack[2..].iter().chain(once(&(sx, sy, 0)))
    ) {
        if grid.signed_get_or_default(*x, *y) != b'.' {
            continue;
        }

        let dx1 = px - x;
        let dy1 = py - y;

        let dx2 = nx - x;
        let dy2 = ny - y;

        let options = HashSet::from([(dx1, dy1), (dx2, dy2)]);

        let c = POSSIBLE_CONNECTERS.iter().find(|c| {
            let next = HashSet::from_iter(possible_connections(**c).iter().copied());
            next == options
        }).unwrap();
        grid.signed_set(*x, *y, *c);
    }

    output!(simple_estimate, estimate_time(&grid))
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
