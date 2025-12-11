use std::str::FromStr;

enum Rotation {
    Left(i32),
    Right(i32),
}

impl FromStr for Rotation {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (dir, value) = s.split_at(1);
        let value: i32 = value.parse().map_err(|_| "Invalid number".to_string())?;
        match dir {
            "L" => Ok(Rotation::Left(value)),
            "R" => Ok(Rotation::Right(value)),
            _ => Err("Invalid direction".to_string()),
        }
    }
}

struct Dial {
    pub pointer: i32,
}

impl Dial {
    fn new(pointer: i32) -> Self {
        Dial { pointer }
    }

    fn rotate(&mut self, rotation: &Rotation) -> i32 {
        let start = self.pointer;
        let end = match rotation {
            Rotation::Left(value) => start - value,
            Rotation::Right(value) => start + value,
        };

        let crossings = match rotation {
            Rotation::Right(_) => end.div_euclid(100) - start.div_euclid(100),
            Rotation::Left(_) => (start - 1).div_euclid(100) - (end - 1).div_euclid(100),
        };

        self.pointer = end.rem_euclid(100);

        crossings
    }
}

fn parse_input() -> impl Iterator<Item = Rotation> {
    include_str!("input.txt")
        .lines()
        .map(|line| line.parse().unwrap())
}

fn part1() -> i32 {
    let mut password = 0;
    let mut dial = Dial::new(50);
    for rotation in parse_input() {
        dial.rotate(&rotation);
        if dial.pointer == 0 {
            password += 1;
        }
    }

    password
}

fn part2() -> i32 {
    let mut password = 0;
    let mut dial = Dial::new(50);
    for rotation in parse_input() {
        password += dial.rotate(&rotation);
    }

    password
}

fn main() {
    println!("Part 1 result: {}", part1());
    println!("Part 2 result: {}", part2());
}
