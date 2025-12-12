use std::{
    ops::{RangeBounds, RangeInclusive},
    str::FromStr,
};

struct InputData {
    ranges: Vec<RangeInclusive<usize>>,
    ingredients: Vec<usize>,
}

impl FromStr for InputData {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut sections = s.split("\n\n");
        let ranges_section = sections.next().ok_or("Missing ranges section")?;
        let ingredients_section = sections.next().ok_or("Missing ingredients section")?;

        let ranges = ranges_section
            .lines()
            .map(|line| {
                let parts: Vec<&str> = line.split('-').collect();
                if parts.len() != 2 {
                    return Err("Invalid range format".to_string());
                }
                let start: usize = parts[0].parse().map_err(|_| "Invalid number".to_string())?;
                let end: usize = parts[1].parse().map_err(|_| "Invalid number".to_string())?;
                Ok(start..=end)
            })
            .collect::<Result<Vec<_>, _>>()?;

        let ingredients = ingredients_section
            .lines()
            .map(|line| line.parse().map_err(|_| "Invalid ingredient".to_string()))
            .collect::<Result<Vec<_>, _>>()?;

        Ok(InputData {
            ranges,
            ingredients,
        })
    }
}

fn parse_input() -> InputData {
    include_str!("input.txt").parse().unwrap()
}

fn part1() -> usize {
    let input = parse_input();
    let mut count = 0;
    for ingredient in input.ingredients.iter() {
        for range in input.ranges.iter() {
            if range.contains(ingredient) {
                count += 1;
                break;
            }
        }
    }

    count
}

fn part2() -> usize {
    let input = parse_input();
    let mut ranges = input.ranges;
    ranges.sort_by_key(|r| *r.start());

    let mut processed_ranges: Vec<RangeInclusive<usize>> = Vec::new();
    processed_ranges.push(ranges[0].clone());

    for range in ranges.iter().skip(1) {
        let last = processed_ranges.last_mut().unwrap();
        if range.start() <= last.end() {
            let new_end = std::cmp::max(*last.end(), *range.end());
            *last = *last.start()..=new_end;
        } else {
            processed_ranges.push(range.clone());
        }
    }

    processed_ranges
        .into_iter()
        .map(|range| range.end() - range.start() + 1)
        .sum()
}

fn main() {
    println!("Part 1 result: {}", part1());
    println!("Part 2 result: {}", part2());
}
