#[derive(Debug)]
enum Operation {
    Add,
    Multiply,
}

#[derive(Debug)]
struct Problem {
    terms: Vec<i64>,
    operation: Operation,
}

impl Problem {
    fn evaluate(&self) -> i64 {
        self.terms
            .iter()
            .copied()
            .reduce(|acc, e| match self.operation {
                Operation::Add => acc + e,
                Operation::Multiply => acc * e,
            })
            .unwrap()
    }
}

fn parse_input_part1() -> Vec<Problem> {
    let lines: Vec<&str> = include_str!("input.txt").lines().collect();
    let operations: Vec<Operation> = lines
        .last()
        .expect("No lines in input")
        .replace(" ", "")
        .chars()
        .map(|c| match c {
            '+' => Operation::Add,
            '*' => Operation::Multiply,
            _ => panic!("Unexpected character in operations line"),
        })
        .collect();

    let length = lines.len();

    let mut terms: Vec<Vec<i64>> = vec![Vec::new(); operations.len()];
    for line in lines.into_iter().take(length - 1) {
        for (j, num) in line.to_string().split_whitespace().enumerate() {
            let value: i64 = num.parse().unwrap();
            terms[j].push(value);
        }
    }

    let mut problems = Vec::new();
    for (i, op) in operations.into_iter().enumerate() {
        problems.push(Problem {
            terms: terms[i].clone(),
            operation: op,
        });
    }

    problems
}

fn parse_block(grid: &Vec<Vec<char>>, start_col: usize, end_col: usize) -> Option<Problem> {
    let mut terms = Vec::new();
    let mut operation = None;
    let num_rows = grid.len();

    // Iterate columns from right to left
    for col in (start_col..=end_col).rev() {
        let mut digits = String::new();

        for row in 0..num_rows {
            let c = grid[row][col];
            if c.is_digit(10) {
                digits.push(c);
            } else if c == '+' {
                operation = Some(Operation::Add);
            } else if c == '*' {
                operation = Some(Operation::Multiply);
            }
        }

        if !digits.is_empty() {
            if let Ok(num) = digits.parse::<i64>() {
                terms.push(num);
            }
        }
    }

    if let Some(op) = operation {
        Some(Problem {
            terms,
            operation: op,
        })
    } else {
        None
    }
}

fn parse_input_part2() -> Vec<Problem> {
    let lines: Vec<&str> = include_str!("input.txt").lines().collect();
    if lines.is_empty() {
        return Vec::new();
    }

    let max_len = lines.iter().map(|l| l.len()).max().unwrap_or(0);
    let num_rows = lines.len();

    // Pad lines and create grid
    let grid: Vec<Vec<char>> = lines
        .iter()
        .map(|line| {
            let mut chars: Vec<char> = line.chars().collect();
            while chars.len() < max_len {
                chars.push(' ');
            }
            chars
        })
        .collect();

    let mut problems = Vec::new();
    let mut start_col = 0;

    for col in 0..max_len {
        // Check if column is separator (all spaces)
        let is_separator = (0..num_rows).all(|row| grid[row][col] == ' ');

        if is_separator {
            if col > start_col {
                // Process block from start_col to col - 1
                if let Some(problem) = parse_block(&grid, start_col, col - 1) {
                    problems.push(problem);
                }
            }
            start_col = col + 1;
        }
    }

    // Process last block if any
    if start_col < max_len {
        if let Some(problem) = parse_block(&grid, start_col, max_len - 1) {
            problems.push(problem);
        }
    }

    problems
}

fn part1() -> i64 {
    let problems = parse_input_part1();
    problems.iter().map(|p| p.evaluate()).sum()
}

fn part2() -> i64 {
    let problems = parse_input_part2();
    problems.iter().map(|p| p.evaluate()).sum()
}

fn main() {
    println!("Part 1 result: {}", part1());
    println!("Part 2 result: {}", part2());
}
