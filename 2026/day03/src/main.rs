use std::{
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

fn p1(input: &[String]) -> usize {
    Forest::from(input).count_squares()
}

fn p2(input: &[String]) -> usize {
    Forest::from(input).count_rotated_squares()
}

type MaybeTree = Option<()>;

struct Forest {
    map: Vec<Vec<MaybeTree>>,
}

impl From<&[String]> for Forest {
    fn from(value: &[String]) -> Self {
        Self {
            map: value
                .iter()
                .map(|line| line.chars().map(|c| (c == '#').then_some(())).collect())
                .collect(),
        }
    }
}

impl Forest {
    fn count_squares(&self) -> usize {
        let mut count = 0;
        let grid_size = self.map.len();

        for y in 0..grid_size {
            for x in 0..grid_size {
                if self.map[y][x].is_none() {
                    continue;
                }
                for candidate in x + 1..grid_size {
                    let square_size = candidate - x;

                    if y + square_size < grid_size
                        && self.map[y][x + square_size].is_some()
                        && self.map[y + square_size][x].is_some()
                        && self.map[y + square_size][x + square_size].is_some()
                    {
                        count += 1;
                    }
                }
            }
        }

        count
    }

    fn count_rotated_squares(&self) -> usize {
        let mut count = 0;
        let grid_size = self.map.len();

        for y in 0..grid_size {
            for x in 0..grid_size {
                if self.map[y][x].is_none() {
                    continue;
                }
                for candidate_x in x + 1..grid_size {
                    for candidate_y in y..grid_size {
                        let offset_x = candidate_x - x;
                        let offset_y = candidate_y - y;

                        if self.map[y + offset_y][x + offset_x].is_some()
                            && y + offset_x < grid_size
                            && x >= offset_y
                            && self.map[y + offset_x][x - offset_y].is_some()
                            && y + offset_y + offset_x < grid_size
                            && x + offset_x >= offset_y
                            && self.map[y + offset_y + offset_x][x + offset_x - offset_y].is_some()
                        {
                            count += 1;
                        }
                    }
                }
            }
        }

        count
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn p1_one_square() {
        let input: Vec<String> = r"#...#
.....
.....
.....
#...#"
            .lines()
            .map(str::to_string)
            .collect();

        assert_eq!(p1(&input), 1);

        let input: Vec<String> = r".#..#
.....
.....
.#..#
....."
            .lines()
            .map(str::to_string)
            .collect();

        assert_eq!(p1(&input), 1);

        let input: Vec<String> = r".....
.....
.##..
.##..
....."
            .lines()
            .map(str::to_string)
            .collect();

        assert_eq!(p1(&input), 1);

        let input: Vec<String> = r"#.###
.##.#
##.##
.#.#.
.##.#"
            .lines()
            .map(str::to_string)
            .collect();

        assert_eq!(p1(&input), 1);
    }

    #[test]
    fn p1_two_squares() {
        let input: Vec<String> = r"#..#
.##.
.##.
#..#"
            .lines()
            .map(str::to_string)
            .collect();

        assert_eq!(p1(&input), 2);

        let input: Vec<String> = r"#...#
.....
..#.#
.....
#.#.#"
            .lines()
            .map(str::to_string)
            .collect();

        assert_eq!(p1(&input), 2);

        let input: Vec<String> = r"#...#..
.......
..#...#
.......
#...#..
.......
..#...#"
            .lines()
            .map(str::to_string)
            .collect();

        assert_eq!(p1(&input), 2);

        let input: Vec<String> = r".##..
.##.#
.....
#.##.
..##."
            .lines()
            .map(str::to_string)
            .collect();

        assert_eq!(p1(&input), 2);
    }

    #[test]
    fn p1_five_squares() {
        let input: Vec<String> = r"#.#.#
.....
#.#.#
.....
#.#.#"
            .lines()
            .map(str::to_string)
            .collect();

        assert_eq!(p1(&input), 5);
    }

    #[test]
    fn p1_thirty_squares() {
        let input: Vec<String> = r"#####
#####
#####
#####
#####"
            .lines()
            .map(str::to_string)
            .collect();

        assert_eq!(p1(&input), 30);
    }

    #[test]
    fn p2_one_square() {
        let input: Vec<String> = r"#...#
.....
.....
.....
#...#"
            .lines()
            .map(str::to_string)
            .collect();

        assert_eq!(p2(&input), 1);

        let input: Vec<String> = r".#...
....#
.....
#....
...#."
            .lines()
            .map(str::to_string)
            .collect();

        assert_eq!(p2(&input), 1);

        let input: Vec<String> = r"..#..
.....
#...#
.....
..#.."
            .lines()
            .map(str::to_string)
            .collect();

        assert_eq!(p2(&input), 1);

        let input: Vec<String> = r"....#..
.......
#......
.......
......#
.......
..#...."
            .lines()
            .map(str::to_string)
            .collect();

        assert_eq!(p2(&input), 1);
    }

    #[test]
    fn p2_five_squares() {
        let input: Vec<String> = r"#.###
.##.#
##.##
.#.#.
.##.#"
            .lines()
            .map(str::to_string)
            .collect();

        assert_eq!(p2(&input), 5);
    }

    #[test]
    fn p2_six_squares() {
        let input: Vec<String> = r"#..#..#
.......
.......
#..#..#
.......
.......
#..#..#"
            .lines()
            .map(str::to_string)
            .collect();

        assert_eq!(p2(&input), 6);

        let input: Vec<String> = r"..#....
....#..
.#....#
...#...
#....#.
..#....
....#.."
            .lines()
            .map(str::to_string)
            .collect();

        assert_eq!(p2(&input), 6);
    }

    #[test]
    fn p2_196_squares() {
        let input: Vec<String> = r"#######
#######
#######
#######
#######
#######
#######"
            .lines()
            .map(str::to_string)
            .collect();

        assert_eq!(p2(&input), 196);
    }
}
