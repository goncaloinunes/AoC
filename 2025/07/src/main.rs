use std::str::FromStr;

#[derive(Debug, PartialEq, Eq)]
enum Cell {
    Empty,
    Splitter,
    Start,
    Beam,
}

#[derive(Debug)]
struct Grid {
    width: usize,
    height: usize,
    cells: Vec<Vec<Cell>>,
    start_position: (usize, usize),
    split_count: usize,
}

impl Grid {
    fn new(grid: Vec<Vec<Cell>>) -> Self {
        let height = grid.len();
        let width = if height > 0 { grid[0].len() } else { 0 };
        let start_position = grid
            .iter()
            .enumerate()
            .find_map(|(y, row)| {
                row.iter().enumerate().find_map(|(x, cell)| {
                    if *cell == Cell::Start {
                        Some((x, y))
                    } else {
                        None
                    }
                })
            })
            .expect("Start position not found in the grid");

        Grid {
            width,
            height,
            cells: grid,
            start_position,
            split_count: 0,
        }
    }

    fn get_cell(&self, position: (usize, usize)) -> Option<&Cell> {
        let (x, y) = position;
        if x < self.width && y < self.height {
            Some(&self.cells[y][x])
        } else {
            None
        }
    }

    fn set_cell(&mut self, position: (usize, usize), cell: Cell) {
        let (x, y) = position;
        if x < self.width && y < self.height {
            self.cells[y][x] = cell;
        }
    }

    fn propagate_beam(&mut self, position: (usize, usize)) -> Vec<(usize, usize)> {
        let cell = match self.get_cell(position) {
            Some(cell) => cell,
            None => return vec![],
        };

        let mut next_positions: Vec<(usize, usize)> = vec![];

        match cell {
            Cell::Empty | Cell::Start => {
                self.set_cell(position, Cell::Beam);
                next_positions.push((position.0, position.1 + 1)); // Move down
            }
            Cell::Splitter => {
                self.set_cell((position.0 - 1, position.1), Cell::Beam);
                self.set_cell((position.0 + 1, position.1), Cell::Beam);
                self.split_count += 1;
                next_positions.push((position.0 - 1, position.1 + 1));
                next_positions.push((position.0 + 1, position.1 + 1));
            }
            Cell::Beam => {}
        }

        next_positions
    }
}

impl FromStr for Grid {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let cells: Vec<Vec<Cell>> = s
            .lines()
            .map(|line| {
                line.chars()
                    .map(|c| match c {
                        '.' => Ok(Cell::Empty),
                        '^' => Ok(Cell::Splitter),
                        'S' => Ok(Cell::Start),
                        _ => Err(format!("Invalid character: {}", c)),
                    })
                    .collect::<Result<Vec<Cell>, String>>()
            })
            .collect::<Result<Vec<Vec<Cell>>, String>>()?;

        Ok(Grid::new(cells))
    }
}

fn parse_input() -> Grid {
    include_str!("input.txt")
        .parse()
        .expect("Failed to parse input")
}

fn part1() -> usize {
    let mut grid = parse_input();
    let mut next_positions = vec![grid.start_position];
    while let Some(position) = next_positions.pop() {
        let new_positions = grid.propagate_beam(position);
        next_positions.extend(new_positions);
    }

    grid.split_count
}

fn part2() -> usize {
    0
}

fn main() {
    println!("Part 1 result: {}", part1());
    println!("Part 2 result: {}", part2());
}
