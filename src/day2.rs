use std::collections::{HashMap, HashSet};

use crate::utils::parser;

pub fn solve(input: String) {
    println!("Part one : {}", solve1(&input));
    println!("Part two : {}", solve2(&input));
}

// better
fn idx(c: char) -> i32 {
    "roygbv".find(c).unwrap() as i32
}

fn cost(from: char, to: char) -> i32 {
    (idx(to) - idx(from) + 5) % 6 + 1
}

fn solve1(input: &String) -> i32 {
    let parsed = parser::parse_vec_char(input);
    parsed
        .iter()
        .fold(('r', 0), |(prev, total), &c| (c, total + cost(prev, c)))
        .1
}

fn solve2(input: &String) -> i32 {
    let order = "roygbvroygbv";
    let parsed = parser::parse_vec_char(input);
    let mut count_map = HashMap::new();
    for c in parsed {
        count_map.entry(c).and_modify(|e| *e += 6).or_insert(0);
    }
    let mut total = 0;
    if let Some(r_cost) = count_map.get(&'r') {
        total += *r_cost + 6;
    }
    let mut done_char = HashSet::from(['r']);
    let mut last_char = 'r';
    for c in order.chars().into_iter().rev() {
        if !done_char.contains(&c)
            && let Some(char_cost) = count_map.get(&c)
        {
            total += char_cost + cost(last_char, c);
            last_char = c;
            done_char.insert(c);
        }
    }
    total
}

#[test]
fn part_one_a() {
    let data = String::from("obbvb");
    let res = solve1(&data);
    assert_eq!(16, res)
}

#[test]
fn part_one_b() {
    let data = String::from("roygbv");
    let res = solve1(&data);
    assert_eq!(11, res)
}

#[test]
fn part_one_c() {
    let data = String::from("vbgyor");
    let res = solve1(&data);
    assert_eq!(30, res)
}

#[test]
fn part_one_d() {
    let data = String::from("vvvvvv");
    let res = solve1(&data);
    assert_eq!(35, res)
}

#[test]
fn part_two_a() {
    let data = String::from("rybryb");
    let res = solve2(&data);
    assert_eq!(32, res)
}

#[test]
fn part_two_b() {
    let data = String::from("vrvbvg");
    let res = solve2(&data);
    assert_eq!(33, res)
}

#[test]
fn part_two_c() {
    let data = String::from("groovyyoyo");
    let res = solve2(&data);
    assert_eq!(55, res)
}

#[test]
fn part_two_d() {
    let data = String::from("roygbvroygbvroygbv");
    let res = solve2(&data);
    assert_eq!(103, res)
}
