use std::collections::HashMap;

use crate::utils::parser;

pub fn solve(input: String) {
    println!("Part one : {}", solve1(&input));
    println!("Part two : {}", solve2(&input));
}

fn count_and_sort(data: Vec<i32>) -> Vec<(i32, i32)> {
    let mut count_map = HashMap::new();
    data.iter().for_each(|entry| {
        count_map.insert(*entry, count_map.get(entry).unwrap_or(&0) + 1);
    });
    let mut ret: Vec<_> = count_map.into_iter().collect();
    ret.sort_by(|a, b| b.1.cmp(&a.1));
    ret
}

fn solve1(input: &String) -> i32 {
    let parsed: Vec<i32> = parser::parse_vec_delimiter(input, "\n");
    let sorted = count_and_sort(parsed);
    sorted.get(0).unwrap().0 * sorted.get(1).unwrap().0 * sorted.get(2).unwrap().0
}

fn solve2(input: &String) -> i32 {
    let parsed: Vec<i32> = parser::parse_vec_delimiter(input, "\n");
    let sorted = count_and_sort(parsed);
    let sorted_len = sorted.len();
    sorted.get(sorted_len - 1).unwrap().0
        * sorted.get(sorted_len - 2).unwrap().0
        * sorted.get(sorted_len - 3).unwrap().0
}

#[test]
fn part_one() {
    let data = String::from(
        "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
",
    );

    let res = solve1(&data);
    assert_eq!(186276, res)
}

#[test]
fn part_two() {
    let data = String::from(
        "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
",
    );

    let res = solve2(&data);
    assert_eq!(193050, res)
}
