use std::fs;
use std::str::FromStr;

pub enum Direction {
    LEFT,
    RIGHT,
}

pub struct Dial {
    pub position: i32,
    pub zeroed: u32,
}

impl Dial {
    pub fn new() -> Self {
        Self {
            position: 50,
            zeroed: 0,
        }
    }

    pub fn turn(&mut self, direction: Direction, amount: u32) {
        let amount = amount % 100; // So we dont underflow when turning more than 100
        match direction {
            Direction::LEFT => self.position = (self.position + 100 - amount as i32) % 100,
            Direction::RIGHT => self.position = (self.position + amount as i32) % 100,
        }
    }

    pub fn turn_stupid(&mut self, direction: Direction, amount: u32) {
        // Brute force "its to late to solve this elegant" solution
        let modifier = match direction {
            Direction::LEFT => -1,
            Direction::RIGHT => 1,
        };
        for _ in 0..amount {
            self.position += modifier;
            if self.position == -1 {
                self.position = 99;
            }
            if self.position == 100 {
                self.position = 0;
            }
            if self.position == 0 {
                self.zeroed += 1;
            }
        }
    }
}

pub fn parse_line(line: &str) -> (Direction, u32) {
    let (d, n) = line.split_at(1);
    let dir = match d {
        "L" => Direction::LEFT,
        "R" => Direction::RIGHT,
        _ => panic!("Invalid direction in line {}", line),
    };
    let amount = u32::from_str(n).expect("Could not parse amount!");
    (dir, amount)
}

fn main() {
    let contents = fs::read_to_string("day1.pzl").expect("Couldnt read day1");
    let lines = contents.lines();

    let mut dial = Dial::new();
    let mut zeroed = 0;
    for line in lines.clone() {
        let (dir, amount) = parse_line(line);
        dial.turn(dir, amount);
        if dial.position == 0 {
            zeroed += 1;
        }
    }
    println!("Part 1: {}", zeroed);

    let mut dial2 = Dial::new();
    for line in lines {
        let (dir, amount) = parse_line(line);
        dial2.turn_stupid(dir, amount);
    }
    println!("Part 2: {}", dial2.zeroed);
}
