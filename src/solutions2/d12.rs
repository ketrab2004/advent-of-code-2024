use std::io::BufRead;
use color_eyre::eyre::Result;
use crate::{Input, Output, misc::{grid::Grid, option::OptionExt, progress::pretty_progress_bar}, output};

fn check_present(grid: &Grid, present: &Grid, x_off: isize, y_off: isize, rotation: isize) -> bool {
    for (x, y, value) in present.iter_signed() {
        if value == b'.' {
            continue;
        }

        let (x, y) = grid.rotate_xy_signed((x, y), rotation);

        if let Some(read) = grid.signed_get(x + x_off, y + y_off) {
            if read != b'.' {
                return false;
            }
        } else {
            return false;
        }
    }

    true
}

fn write_present(grid: &mut Grid, present: &Grid, x_off: isize, y_off: isize, rotation: isize, write: Option<u8>) {
    for (x, y, value) in present.iter_signed() {
        if value == b'.' {
            continue;
        }

        let (x, y) = grid.rotate_xy_signed((x, y), rotation);

        grid.signed_set(x + x_off, y + y_off, match write {
            Some(value) => value,
            None => value
        });
    }
}

fn find_next_option(grid: &Grid, present: &Grid, pos: (isize, isize), rotation: isize, skip_current: bool)
    -> Option<((isize, isize), isize)>
{
    let (x_area, y_area) = grid.get_size_signed();
    let (x_off, y_off) = pos;
    let (present_width, present_height) = present.get_size_signed();

    let mut skip = skip_current;

    for y in y_off..y_area-present_height {
        for x in x_off..x_area-present_width {
            for rot in rotation..4 {
                if skip {
                    skip = false;
                    continue;
                }

                if check_present(&grid, present, x, y, rot) {
                    return Some(((x, y), rot));
                }
            }
        }
    }

    None
}

pub fn solve(input: Input) -> Output {
    let mut presents = Vec::new();
    let mut problems = Vec::new();

    let mut buffer = Vec::new();
    let mut expecting = false;
    for line in input.lines() {
        let line = line?;

        if line.ends_with(":") {
            expecting = true;
            continue;
        } else if expecting {
            if line.is_empty() {
                expecting = false;
                presents.push(Grid::from_string(buffer.join("\n"))?);
                buffer.clear();
            } else {
                buffer.push(line);
            }
            continue;
        }

        let (dim, counts) = line.split_once(":").unwrap_or_err()?;
        let (x, y) = dim.trim_ascii().split_once("x").unwrap_or_err()?;
        let (x, y) = (x.parse()?, y.parse()?);
        let counts = counts.trim_ascii()
            .split_ascii_whitespace()
            .map(|s| s.parse::<i32>()).collect::<Result<Vec<_>, _>>()?;

        problems.push(((x, y), counts));
    }


    let present_areas = presents.iter()
        .map(|present| present.iter().filter(|(_,_,c)| *c != b'.').count())
        .collect::<Vec<_>>();
    let present_max_bound = presents.iter().map(|present| {
        let (width, height) = present.get_size_signed();
        width * height
    }).max().unwrap_or_err()?;

    let progress = pretty_progress_bar(problems.len() as u64);

    let mut can_fit = 0;
    for ((x, y), counts) in problems {
        let required_spaces = present_areas.iter().zip(counts.iter())
            .map(|(size, count)| *size * *count as usize).sum::<usize>();
        if required_spaces > x * y {
            progress.inc(1);
            continue;
        }
        if counts.iter().sum::<i32>() * present_max_bound as i32 <= ((x as f32 / 3f32).floor() * (y as f32 / 3f32).floor() * 9f32) as i32 {
            progress.inc(1);
            can_fit += 1;
            continue;
        }


        let mut grid = Grid::from_size(x, y, b'.');

        let first_present_i = counts.iter().position(|count| *count > 0).unwrap_or_err()?;
        let last_present_i = counts.iter().rposition(|count| *count > 0).unwrap_or_err()?;

        let (first_pos, first_rot) = find_next_option(&grid, &presents[first_present_i], (0, 0), 0, false).unwrap_or_err()?;
        write_present(&mut grid, &presents[first_present_i], first_pos.0, first_pos.1, first_rot, None);
        let mut stack = vec![(first_present_i, 0, first_pos, first_rot)];

        while let Some((cur_present_i, cur_present_n, cur_pos, cur_rotation)) = stack.pop() {
            println!("[{}] {cur_present_i}/{last_present_i} {cur_present_n}/{} {cur_pos:?} {cur_rotation}\n[{stack:?}] {grid:?}", stack.len(), counts[cur_present_i]);

            //TODO flip so cur is where to search instead of like this

            let mut present_n = cur_present_n + 1;
            let mut present_i = cur_present_i;
            while present_i <= last_present_i && present_n >= counts[present_i] {
                present_i += 1;
                present_n = 0;
            }
            if present_i > last_present_i {
                can_fit += 1;
                break;
            }

            let next = if present_n != cur_present_n || present_i != cur_present_i {
                find_next_option(&grid, &presents[present_i], (0, 0), 0, false)
            } else {
                find_next_option(&grid, &presents[present_i], cur_pos, cur_rotation, true)
            };

            if let Some((next_pos, next_rot)) = next {
                write_present(&mut grid, &presents[present_i], next_pos.0, next_pos.1, next_rot, Some(b'.' + 1 + present_i as u8));
                println!("Writing {present_i} to {next_pos:?} with {next_rot}");
                stack.push((cur_present_i, cur_present_n, cur_pos, cur_rotation));
                stack.push((present_i, present_n, next_pos, next_rot));
            } else {
                println!("Unwriting {cur_present_i} from {cur_pos:?} with {cur_rotation}");
                write_present(&mut grid, &presents[cur_present_i], cur_pos.0, cur_pos.1, cur_rotation, Some(b'.'));

                let (i, _, (x, y), rot) = stack.pop().unwrap_or_err()?;
                write_present(&mut grid, &presents[i], x, y, rot, Some(b'.'));
                // do something with this
            }
        }
        dbg!(grid);

        progress.inc(1);
    }

    output!(can_fit)
}


#[test]
fn test() {
    use crate::misc::test::test_solver;

    test_solver(solve, indoc::indoc! {"
        0:
        ###
        ##.
        ##.

        1:
        ###
        ##.
        .##

        2:
        .##
        ###
        ##.

        3:
        ##.
        ###
        ##.

        4:
        ###
        #..
        ###

        5:
        ###
        .#.
        ###

        4x4: 0 0 0 0 2 0
        12x5: 1 0 1 0 2 2
        12x5: 1 0 1 0 3 2
    "}, output!(2));
}
