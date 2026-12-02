use regex::Regex;
use std::{collections::HashMap};

use crate::{traits::day::Day, utils::parse_input_data};

#[derive(Default)]
pub struct Day1;

fn parse_turns(input: &str) -> HashMap<i32, i32> {
    let mut count: HashMap<i32, i32> = HashMap::new();

    let rows = parse_input_data::parse_input_to_rows(input);
    let regex = Regex::new(r"(\d+)").unwrap();
    let captures = parse_input_data::captures_per_row(rows, &regex);

    captures
        .iter()
        .for_each(|capture| {
            let value: i32 = capture.first().unwrap().first().unwrap().parse().unwrap();
            match count.get(&value) {
                Some(findings) => count.insert(value, findings + 1),
                None => count.insert(value, 1),
            };
        });

    count
}

fn sorted(counts: HashMap<i32, i32>) -> Vec<i32> {
    let mut sorted: Vec<(&i32, &i32)> = counts.iter().collect();
    sorted.sort_by_key(|(_, value)| *value);
    sorted.iter().map(|(key, _)| **key).collect()
}

fn score(sorted_list: Vec<i32>) -> String {
    if sorted_list.len() < 3 {
        return format!("Invalid sorted list length (< 3): {}", sorted_list.len());
    }
    format!("{}", sorted_list[0]*sorted_list[1]*sorted_list[2])
}

impl Day for Day1 {
    fn part1(&self, input: &str) -> String {
        let counts = parse_turns(input);
        let mut sorted = sorted(counts);
        sorted.reverse();
        score(sorted)
    }

    fn part2(&self, input: &str) -> String {
        let counts = parse_turns(input);
        let sorted = sorted(counts);
        score(sorted)
    }
}

#[cfg(test)]
mod day1_2026_tests {
    use super::*;

    const EXAMPLE_INPUT: &str = r#"
        57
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
    "#;

    #[test]
    fn test_2026_day1_part1() {
        let day = Day1::default();
        assert_eq!(day.part1(EXAMPLE_INPUT), "186276")
    }

    #[test]
    fn test_2026_day1_part2() {
        let day = Day1::default();
        assert_eq!(day.part2(EXAMPLE_INPUT), "193050")
    }
}
