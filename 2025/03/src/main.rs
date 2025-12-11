use std::str::FromStr;

struct Bank {
    batteries: Vec<i32>,
}

impl FromStr for Bank {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let batteries = s
            .chars()
            .map(|c| {
                c.to_digit(10)
                    .ok_or_else(|| format!("Invalid character: {}", c))
                    .map(|d| d as i32)
            })
            .collect::<Result<Vec<_>, _>>()?;

        Ok(Bank { batteries })
    }
}

fn parse_input() -> impl Iterator<Item = Bank> {
    include_str!("input.txt")
        .lines()
        .map(|line| line.parse().unwrap())
}

// fn calculate_max_energy(bank: &Bank) -> i32 {
//     let mut max = 0;
//     for i in 0..bank.batteries.len() {
//         for j in (i + 1)..bank.batteries.len() {
//             let energy = bank.batteries[i] * 10 + bank.batteries[j];
//             if energy > max {
//                 max = energy;
//             }
//         }
//     }
//     max
// }

fn get_max_value_and_index(elements: &[i32]) -> (i32, usize) {
    let mut max_value = elements[0];
    let mut max_index = 0;

    for (index, &value) in elements.iter().enumerate() {
        if value > max_value {
            max_value = value;
            max_index = index;
        }
    }

    (max_value, max_index)
}

fn calculate_max_energy(bank: &Bank, n: usize) -> usize {
    let mut max: usize = 0;
    let mut maximums_and_indices: Vec<(i32, usize)> = Vec::new();
    let mut left_bound: usize = 0;

    for i in 1..=n {
        let (max_value, max_index) = get_max_value_and_index(
            &bank.batteries[(left_bound) as usize..bank.batteries.len() - n + i],
        );
        maximums_and_indices.push((max_value, max_index));
        left_bound += max_index + 1;
    }

    for i in 0..maximums_and_indices.len() {
        max += maximums_and_indices[i].0 as usize
            * 10_usize.pow(((n - i - 1) as usize).try_into().unwrap());
    }

    max
}

fn part1() -> usize {
    parse_input()
        .map(|bank| calculate_max_energy(&bank, 2))
        .sum()
}

fn part2() -> usize {
    parse_input()
        .map(|bank| calculate_max_energy(&bank, 12))
        .sum()
}

fn main() {
    println!("Part 1 result: {}", part1());
    println!("Part 2 result: {}", part2());
}
