use std::str::FromStr;

#[derive(Debug, PartialEq, Eq)]
enum Cell {
    Empty,
    Paper,
}

#[derive(Debug)]
struct Grid {
    width: usize,
    height: usize,
    cells: Vec<Vec<Cell>>,
}

impl Grid {
    fn new(grid: Vec<Vec<Cell>>) -> Self {
        let height = grid.len();
        let width = if height > 0 { grid[0].len() } else { 0 };
        Grid {
            width,
            height,
            cells: grid,
        }
    }

    fn get_cell(&self, x: usize, y: usize) -> Option<&Cell> {
        if x < self.width && y < self.height {
            Some(&self.cells[y][x])
        } else {
            None
        }
    }

    fn remove_cell(&mut self, x: usize, y: usize) {
        if x < self.width && y < self.height {
            self.cells[y][x] = Cell::Empty;
        }
    }

    fn get_adjacent_cells(&self, x: usize, y: usize) -> Vec<&Cell> {
        let mut adjacent: Vec<&Cell> = Vec::new();

        let directions = [
            (-1, -1),
            (-1, 0),
            (-1, 1),
            (0, -1),
            (0, 1),
            (1, -1),
            (1, 0),
            (1, 1),
        ];

        for (dx, dy) in directions.iter() {
            let nx = x as isize + dx;
            let ny = y as isize + dy;

            if nx >= 0 && nx < self.width as isize && ny >= 0 && ny < self.height as isize {
                adjacent.push(&self.cells[ny as usize][nx as usize]);
            }
        }

        adjacent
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
                        '@' => Ok(Cell::Paper),
                        _ => Err(format!("Invalid character: {}", c)),
                    })
                    .collect::<Result<Vec<Cell>, String>>()
            })
            .collect::<Result<Vec<Vec<Cell>>, String>>()?;

        Ok(Grid::new(cells))
    }
}

fn parse_input() -> Grid {
    include_str!("input.txt").parse().unwrap()
}

fn find_positions_to_remove(grid: &Grid) -> Vec<(usize, usize)> {
    let mut positions = Vec::new();
    for y in 0..grid.height {
        for x in 0..grid.width {
            if grid.get_cell(x, y) == Some(&Cell::Paper) {
                let adjacent = grid.get_adjacent_cells(x, y);
                let paper_count = adjacent
                    .iter()
                    .filter(|&&cell| matches!(cell, Cell::Paper))
                    .count();
                if paper_count < 4 {
                    positions.push((x, y));
                }
            }
        }
    }

    positions
}

fn part1() -> usize {
    let grid = parse_input();
    find_positions_to_remove(&grid).len()
}

fn part2() -> usize {
    let mut grid = parse_input();
    let mut sum = 0;

    loop {
        let positions = find_positions_to_remove(&grid);
        if positions.is_empty() {
            break;
        }

        for (x, y) in positions.iter() {
            grid.remove_cell(*x, *y);
        }

        sum += positions.len();
    }

    sum
}

fn main() {
    println!("Part 1 result: {}", part1());
    println!("Part 2 result: {}", part2());
}
