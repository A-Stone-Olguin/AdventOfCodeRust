use crate::{traits::day::Day, utils::parse_input_data};
use regex::Regex;
use std::ops::{Add, Sub};


#[derive(Default)]
pub struct Day2;

#[repr(i32)]
#[derive(Debug, Clone, Copy)]
enum Color {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

impl Add for Color {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        match (self as i32 + rhs as i32) % 6 {
            0 => Self::Red,
            1 => Self::Orange,
            2 => Self::Yellow,
            3 => Self::Green,
            4 => Self::Blue,
            5 => Self::Violet,
            _ => unreachable!()
        }
    }
}

impl Sub for Color {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        match (self as i32 - rhs as i32).rem_euclid(6) {
            0 => Self::Red,
            1 => Self::Orange,
            2 => Self::Yellow,
            3 => Self::Green,
            4 => Self::Blue,
            5 => Self::Violet,
            _ => unreachable!()
        }
    }
}

fn distance(source: &Color, destination: &Color) -> i32 {
    let distance = (*source - *destination) as i32;
    6 - distance.rem_euclid(6)
}

fn parse(input: &str) -> Vec<&Color> {
    let rows = parse_input_data::parse_input_to_rows(input);
    let regex = Regex::new(r"\w").unwrap();
    let matches = parse_input_data::matches_per_row(rows, &regex);

    let mut locations: Vec<&Color> = matches.iter().flat_map(|m| {
        m.iter().map(|item| {
            match item.as_str() {
                "r" => &Color::Red,
                "o" => &Color::Orange,
                "y" => &Color::Yellow,
                "g" => &Color::Green,
                "b" => &Color::Blue,
                "v" => &Color::Violet,
                _ => &Color::Red,
            }
        })
    }).collect();

    locations.insert(0, &Color::Red);
    locations
}

fn calculate_distance(colors: Vec<&Color>) -> String {
    colors
        .as_slice()
        .windows(2)
        .map(|pair| distance(pair[0], pair[1]))
        .sum::<i32>()
        .to_string()
}

fn rearrange(colors: Vec<&Color>) -> Vec<&Color> {
    let mut sorted = vec![colors[0]];
    let mut remaining = colors[1..].to_vec();

    while !remaining.is_empty() {
        let current = sorted.last().unwrap();

        let (i, _) = remaining
            .iter()
            .enumerate()
            .max_by_key(|(_, color)| distance(current, **color))
            .unwrap();

        sorted.push(remaining.remove(i));
    }

    sorted
}

impl Day for Day2 {
    fn part1(&self, input: &str) -> String {
        calculate_distance(parse(input))
    }

    fn part2(&self, input: &str) -> String {
        calculate_distance(rearrange(parse(input)))
    }
}

#[cfg(test)]
mod day2_2026_tests {
    use super::*;

    const EXAMPLE_INPUT: &str = r#"
    roygbv
    "#;
    const EXAMPLE_INPUT2: &str = "vbgyor";
    const EXAMPLE_INPUT3: &str = "vvvvvv";
    const EXAMPLE_INPUT4: &str = "obbvb";
    const EXAMPLE_INPUT5: &str = "rybryb";
    const EXAMPLE_INPUT6: &str = "vrvbvg";
    const EXAMPLE_INPUT7: &str = "groovyyoyo";
    const EXAMPLE_INPUT8: &str = "roygbvroygbvroygbv";

    #[test]
    fn test_2026_day2_part1() {
        let day = Day2::default();
        assert_eq!(day.part1(EXAMPLE_INPUT), "11");
        assert_eq!(day.part1(EXAMPLE_INPUT2), "30");
        assert_eq!(day.part1(EXAMPLE_INPUT3), "35");
        assert_eq!(day.part1(EXAMPLE_INPUT4), "16")
    }

    #[test]
    fn test_2026_day2_part2() {
        let day = Day2::default();
        assert_eq!(day.part2(EXAMPLE_INPUT5), "32");
        assert_eq!(day.part2(EXAMPLE_INPUT6), "33");
        assert_eq!(day.part2(EXAMPLE_INPUT7), "55");
        assert_eq!(day.part2(EXAMPLE_INPUT8), "103")
    }
}