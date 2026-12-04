use std::{collections::HashSet, println};

use crate::utils::{self, direction::Direction, parser, position::Position};

pub fn solve(input: String) {
    println!("Part one : {}", solve1(&input));
    println!("Part two : {}", solve2(&input));
}

fn solve1(input: &String) -> i32 {
    let map = utils::grid::Grid::from(parser::parse_double_vec(input));
    let mut count = 0;
    for (pos, cell) in map.enumerate() {
        if *cell == '#' {
            let mut distance = 0;
            let mut checking_cell = pos;
            while let Some(neighbour) = map.get_from_pos(checking_cell + Direction::Rigth.pos()) {
                distance += 1;
                if *neighbour == '#'
                    && *map
                        .get_from_pos(pos + Position::from(0, distance))
                        .unwrap_or(&'.')
                        == '#'
                    && *map
                        .get_from_pos(pos + Position::from(distance, distance))
                        .unwrap_or(&'.')
                        == '#'
                {
                    count += 1
                }
                checking_cell = checking_cell + Direction::Rigth.pos();
            }
        }
    }
    count
}

fn solve2(input: &String) -> i32 {
    let map = utils::grid::Grid::from(parser::parse_double_vec(input));
    let mut found = HashSet::new();
    let mut count = 0;
    let is_rock = |p| map.get_from_pos(p) == Some(&'#');
    for (pos, cell) in map.enumerate() {
        if *cell == '#' {
            for (pos_2, cell_2) in map.enumerate() {
                if pos_2 <= pos {
                    continue;
                }
                if *cell_2 == '#' {
                    let diff = pos_2 - pos;
                    let bottom_left = pos + Position::from_i32(-diff.y_i32(), diff.x_i32());
                    let bottom_right = bottom_left + diff;
                    if is_rock(bottom_left) && is_rock(bottom_right) {
                        let mut square = Vec::from([pos, pos_2, bottom_left, bottom_right]);
                        square.sort();
                        if found.insert(square) {
                            count += 1;
                        }
                    }
                }
            }
        }
    }
    count
}

#[test]
fn part_one_a() {
    let data = String::from(
        "\
#...#
.....
.....
.....
#...#\
",
    );
    let res = solve1(&data);
    assert_eq!(1, res)
}

#[test]
fn part_one_b() {
    let data = String::from(
        "\
.#..#
.....
.....
.#..#
.....\
",
    );
    let res = solve1(&data);
    assert_eq!(1, res)
}

#[test]
fn part_one_c() {
    let data = String::from(
        "\
.....
.....
.##..
.##..
.....\
",
    );
    let res = solve1(&data);
    assert_eq!(1, res)
}

#[test]
fn part_one_d() {
    let data = String::from(
        "\
#.###
.##.#
##.##
.#.#.
.##.#\
",
    );
    let res = solve1(&data);
    assert_eq!(1, res)
}

#[test]
fn part_one_e() {
    let data = String::from(
        "\
#..#
.##.
.##.
#..#\
",
    );
    let res = solve1(&data);
    assert_eq!(2, res)
}

#[test]
fn part_one_f() {
    let data = String::from(
        "\
#...#
.....
..#.#
.....
#.#.#\
",
    );
    let res = solve1(&data);
    assert_eq!(2, res)
}

#[test]
fn part_one_g() {
    let data = String::from(
        "\
#...#..
.......
..#...#
.......
#...#..
.......
..#...#\
",
    );
    let res = solve1(&data);
    assert_eq!(2, res)
}

#[test]
fn part_one_h() {
    let data = String::from(
        "\
.##..
.##.#
.....
#.##.
..##.\
",
    );
    let res = solve1(&data);
    assert_eq!(2, res)
}

#[test]
fn part_one_j() {
    let data = String::from(
        "\
#.#.#
.....
#.#.#
.....
#.#.#\
",
    );
    let res = solve1(&data);
    assert_eq!(5, res)
}

#[test]
fn part_one_k() {
    let data = String::from(
        "\
#####
#####
#####
#####
#####\
",
    );
    let res = solve1(&data);
    assert_eq!(30, res)
}

#[test]
fn part_two_a() {
    let data = String::from(
        "\
#...#
.....
.....
.....
#...#\
",
    );
    let res = solve2(&data);
    assert_eq!(1, res)
}

#[test]
fn part_two_b() {
    let data = String::from(
        "\
.#...
....#
.....
#....
...#.\
",
    );
    let res = solve2(&data);
    assert_eq!(1, res)
}

#[test]
fn part_two_c() {
    let data = String::from(
        "\
..#..
.....
#...#
.....
..#..\
",
    );
    let res = solve2(&data);
    assert_eq!(1, res)
}

#[test]
fn part_two_d() {
    let data = String::from(
        "\
....#..
.......
#......
.......
......#
.......
..#....\
",
    );
    let res = solve2(&data);
    assert_eq!(1, res)
}

#[test]
fn part_two_e() {
    let data = String::from(
        "\
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#\
",
    );
    let res = solve2(&data);
    assert_eq!(6, res)
}

#[test]
fn part_two_f() {
    let data = String::from(
        "\
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..\
",
    );
    let res = solve2(&data);
    assert_eq!(6, res)
}

#[test]
fn part_two_g() {
    let data = String::from(
        "\
#.###
.##.#
##.##
.#.#.
.##.#\
",
    );
    let res = solve2(&data);
    assert_eq!(5, res)
}

#[test]
fn part_two_h() {
    let data = String::from(
        "\
#######
#######
#######
#######
#######
#######
#######\
",
    );
    let res = solve2(&data);
    assert_eq!(196, res)
}
