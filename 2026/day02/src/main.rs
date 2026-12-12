use std::{
    collections::VecDeque,
    fs::File,
    io::{self, BufRead, BufReader},
    path::Path,
};

fn main() -> io::Result<()> {
    let input = read_input()?;

    let p1_result = p1(&input);

    println!("Part 1 result: {p1_result}");

    let p2_result = p2(&input);

    println!("Part 2 result: {p2_result}");

    Ok(())
}

fn read_input() -> io::Result<Vec<String>> {
    let file = File::open(Path::new(env!("CARGO_MANIFEST_DIR")).join("input/raw.txt"))?;
    BufReader::new(file).lines().collect::<Result<_, _>>()
}

fn p1(input: &[String]) -> isize {
    Program::from(&input[0]).run()
}

fn p2(input: &[String]) -> isize {
    Program::from(&input[0]).optimised_run()
}

#[derive(Clone, Copy, Debug)]
enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl From<char> for Waypoint {
    fn from(value: char) -> Self {
        match value {
            'r' => Waypoint::Red,
            'o' => Waypoint::Orange,
            'y' => Waypoint::Yellow,
            'g' => Waypoint::Green,
            'b' => Waypoint::Blue,
            'v' => Waypoint::Violet,
            _ => panic!(),
        }
    }
}

static WAYPOINT_START: Waypoint = Waypoint::Red;
static WAYPOINT_MAX: isize = 6;

impl Waypoint {
    fn value(&self) -> isize {
        match self {
            Waypoint::Red => 1,
            Waypoint::Orange => 2,
            Waypoint::Yellow => 3,
            Waypoint::Green => 4,
            Waypoint::Blue => 5,
            Waypoint::Violet => WAYPOINT_MAX,
        }
    }

    fn step(&self, waypoint: &Waypoint) -> isize {
        match (waypoint.value() - self.value()).rem_euclid(WAYPOINT_MAX) {
            0 => WAYPOINT_MAX,
            diff => diff,
        }
    }
}

struct Program {
    waypoints: Vec<Waypoint>,
}

impl From<&String> for Program {
    fn from(value: &String) -> Self {
        Self {
            waypoints: value.chars().map(Into::into).collect(),
        }
    }
}

impl Program {
    fn run(&self) -> isize {
        let mut waypoints: VecDeque<_> = self.waypoints.clone().into();
        let mut current_waypoint = WAYPOINT_START;
        let mut distance = 0;

        while let Some(waypoint) = waypoints.pop_front() {
            distance += current_waypoint.step(&waypoint);
            current_waypoint = waypoint;
        }

        distance
    }

    fn optimised_run(&self) -> isize {
        let mut waypoints: VecDeque<_> = self.waypoints.clone().into();
        let mut current_waypoint = WAYPOINT_START;
        let mut distance = 0;

        while let Some(waypoint) = waypoints.pop_biggest_step(&current_waypoint) {
            distance += current_waypoint.step(&waypoint);
            current_waypoint = waypoint;
        }

        distance
    }
}

trait VecDequeWaypoint {
    fn pop_biggest_step(&mut self, waypoint: &Waypoint) -> Option<Waypoint>;
}

impl VecDequeWaypoint for VecDeque<Waypoint> {
    fn pop_biggest_step(&mut self, waypoint: &Waypoint) -> Option<Waypoint> {
        let biggest_step_index = self
            .iter()
            .enumerate()
            .max_by(|(_, a), (_, b)| waypoint.step(a).cmp(&waypoint.step(b)))
            .map(|(index, _)| index);

        if let Some(index) = biggest_step_index {
            return self.remove(index);
        }
        None
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn p1_basic_usecase1() {
        let input = vec!["obbvb".to_string()];

        assert_eq!(p1(&input), 16);
    }

    #[test]
    fn p1_basic_usecase2() {
        let input = vec!["roygbv".to_string()];

        assert_eq!(p1(&input), 11);
    }

    #[test]
    fn p1_basic_usecase3() {
        let input = vec!["vbgyor".to_string()];

        assert_eq!(p1(&input), 30);
    }

    #[test]
    fn p1_basic_usecase4() {
        let input = vec!["vvvvvv".to_string()];

        assert_eq!(p1(&input), 35);
    }

    #[test]
    fn p2_basic_usecase() {
        let input = vec!["rybryb".to_string()];

        assert_eq!(p2(&input), 32);
    }

    #[test]
    fn p2_basic_usecase2() {
        let input = vec!["vrvbvg".to_string()];

        assert_eq!(p2(&input), 33);
    }

    #[test]
    fn p2_basic_usecase3() {
        let input = vec!["groovyyoyo".to_string()];

        assert_eq!(p2(&input), 55);
    }

    #[test]
    fn p2_basic_usecase4() {
        let input = vec!["roygbvroygbvroygbv".to_string()];

        assert_eq!(p2(&input), 103);
    }
}
