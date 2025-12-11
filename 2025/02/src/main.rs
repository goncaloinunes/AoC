use std::str::FromStr;

struct Range {
    start: i64,
    end: i64,
}

impl Range {
    fn new(start: i64, end: i64) -> Self {
        Range { start, end }
    }

    fn is_number_invalid_part1(number: i64) -> bool {
        let string = number.to_string();
        if string.len() % 2 != 0 {
            return false;
        }

        let part1 = &string[..string.len() / 2];
        let part2 = &string[string.len() / 2..];

        part1 == part2
    }

    fn is_number_invalid_part2(number: i64) -> bool {
        let string = number.to_string();
        for chunk_size in 1..=string.len() / 2 {
            let chunks = string.as_bytes().chunks(chunk_size).collect::<Vec<&[u8]>>();

            // all chunks must be of equal size
            if chunks.iter().any(|c| c.len() != chunk_size) {
                continue;
            }

            if chunks.iter().fold(true, |acc, c| acc && *c == chunks[0]) {
                return true;
            }
        }

        false
    }
}

impl FromStr for Range {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parts: Vec<&str> = s.split('-').collect();
        if parts.len() != 2 {
            return Err("Invalid range format".to_string());
        }

        let start: i64 = parts[0]
            .parse()
            .map_err(|_| "Invalid start number".to_string())?;
        let end: i64 = parts[1]
            .parse()
            .map_err(|_| "Invalid end number".to_string())?;
        Ok(Range::new(start, end))
    }
}

fn parse_input() -> impl Iterator<Item = Range> {
    include_str!("input.txt")
        .split(',')
        .map(|r| r.parse().unwrap())
}

fn part1() -> i64 {
    let ranges = parse_input();
    let mut sum_invalid: i64 = 0;
    for range in ranges {
        for number in range.start..=range.end {
            if Range::is_number_invalid_part1(number) {
                sum_invalid += number;
            }
        }
    }

    sum_invalid
}

fn part2() -> i64 {
    let ranges = parse_input();
    let mut sum_invalid: i64 = 0;
    for range in ranges {
        for number in range.start..=range.end {
            if Range::is_number_invalid_part2(number) {
                sum_invalid += number;
            }
        }
    }

    sum_invalid
}

fn main() {
    println!("Part 1 result: {}", part1());
    println!("Part 2 result: {}", part2());
}
