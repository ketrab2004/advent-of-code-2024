use std::{cmp::Reverse, collections::{HashMap, HashSet, VecDeque}, io::BufRead};
use color_eyre::eyre::Result;
use itertools::all;
use priority_queue::PriorityQueue;

use crate::{Input, Output, misc::{grid::Grid, progress::pretty_progress_bar, vector2::directions}, output};

pub fn solve_block(grid: &Grid) -> Result<(isize, isize)> {
    let mut block_sum = 0;

    let mut starts = Vec::new();
    let mut ends = Vec::new();
    for (sx, sy, c) in grid.iter_signed() {
        if c != b'@' {
            continue;
        }
        starts.push((sx, sy));

        let mut visited = HashSet::from([(sx, sy)]);
        let mut stack = VecDeque::from([((sx, sy), 0)]);
        while let Some(((x, y), depth)) = stack.pop_front() {
            if grid.signed_get_or_default(x, y) == b'S' {
                block_sum += depth;
                ends.push((x, y));
                break;
            }

            for (dx, dy) in directions::<isize>() {
                let nx = x + dx;
                let ny = y + dy;
                let pos = (nx, ny);

                if visited.contains(&pos) {
                    continue;
                } else if grid.signed_get_or_default(nx, ny) == b'#' {
                    continue;
                }
                visited.insert(pos);
                stack.push_back((pos, depth + 1));
            }
        }
    }


    starts.shrink_to_fit();
    ends.shrink_to_fit();
    let mut broadcast_sum = 0;
    let mut visited = HashMap::from([(starts.clone(), 0)]);
    let mut stack = PriorityQueue::new();
    stack.push((starts.clone(), 0), Reverse(0));
    while let Some(((posses, depth), _)) = stack.pop() {
        if all(posses.iter(), |(x, y)| grid.signed_get_or_default(*x, *y) == b'S') {
            broadcast_sum = depth;
            break;
        }

        if visited[&posses] < depth {
            continue;
        }

        for (dx, dy) in directions::<isize>() {
            let nexts: Vec<_> = posses.iter().map(|(x, y)| {
                let mut nx = x + dx;
                let mut ny = y + dy;
                if grid.signed_get_or_default(nx, ny) == b'#' {
                    nx = *x;
                    ny = *y;
                }
                (nx, ny)
            }).collect();

            if let Some(prev_depth) = visited.get(&nexts) {
                if depth + 1 < *prev_depth {
                    visited.insert(nexts.clone(), depth + 1);
                } else {
                    continue;
                }
            } else {
                visited.insert(nexts.clone(), depth + 1);
            }

            let max_dist = nexts.iter().zip(&ends)
                .map(|((nx, ny), (ex, ey))| (ex - nx).abs() + (ey - ny).abs())
                .max().unwrap();

            visited.insert(nexts.clone(), depth + 1);
            stack.push((nexts, depth + 1), Reverse(depth + 1 + max_dist));
        }
    }

    Ok((block_sum, broadcast_sum))
}

pub fn solve(input: Input) -> Output {
    let mut total = 1;
    let mut total2 = 1;

    let mut blocks = Vec::new();
    let mut block = Vec::new();
    for line in input.lines() {
        let line = line?;
        if !line.is_empty() {
            block.push(line);
            continue;
        }

        blocks.push(Grid::from(block.iter())?);
        block.clear();
    }

    if block.len() > 0 {
        blocks.push(Grid::from(block.iter())?);
        block.clear();
    }

    let progress = pretty_progress_bar(blocks.len() as u64);
    for block in blocks {
        let (grid_sum, broadcast_sum) = solve_block(&block)?;
        total *= grid_sum;
        total2 *= broadcast_sum;
        progress.inc(1);
    }
    progress.finish();

    output!(total, total2)
}


#[test]
fn test() {
    use crate::misc::test::test_solver;

    test_solver(solve, indoc::indoc! {"
        ###################
        #@#...#@....#@....#
        #.#.#.#.###.#.#####
        #...#.#.#.#.#.#...#
        #.#####.#.#.#.#.#.#
        #....S#...#S#...#S#
        ###################
    "}, output!(28, 21));

    test_solver(solve, indoc::indoc! {"
        #########################
        #@..#.#@....#@..#.#@....#
        #.###.#.#####.#.#.#####.#
        #.....#.#...#.#.#.#.#...#
        #####.#.#.###.###.#.#.###
        #....S#....S#....S#....S#
        #########################
    "}, output!(36, 16));

    test_solver(solve, indoc::indoc! {"
        #########################
        #@..#...#@....#.#@......#
        #.#.#.#.#.#####.#.#.#####
        #.#...#.#.#.....#.#.....#
        #.#######.#.###.#.#####.#
        #...#...#.#...#.#.#...#.#
        #.#.#.###.###.#.#.###.#.#
        #.#....S#.....#S#...#..S#
        #########################
    "}, output!(48, 34));

    test_solver(solve, indoc::indoc! {"
        ###################
        #@#...#@....#@....#
        #.#.#.#.###.#.#####
        #...#.#.#.#.#.#...#
        #.#####.#.#.#.#.#.#
        #....S#...#S#...#S#
        ###################

        #########################
        #@..#.#@....#@..#.#@....#
        #.###.#.#####.#.#.#####.#
        #.....#.#...#.#.#.#.#...#
        #####.#.#.###.###.#.#.###
        #....S#....S#....S#....S#
        #########################
    "}, output!(1008, 336));
}
