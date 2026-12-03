use std::{
    collections::{HashMap, HashSet},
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
    Crates::from(input)
        .most_common_ids()
        .iter()
        .take(3)
        .product()
}

fn p2(input: &[String]) -> usize {
    Crates::from(input)
        .most_common_ids()
        .iter()
        .rev()
        .take(3)
        .product()
}

struct Crates {
    ids: Vec<usize>,
}

impl From<&[String]> for Crates {
    fn from(value: &[String]) -> Self {
        Self {
            ids: value.iter().map(|v| v.parse().unwrap()).collect(),
        }
    }
}

impl Crates {
    fn most_common_ids(&self) -> Vec<usize> {
        let mut occurrences = HashMap::new();
        let mut unique_ids = HashSet::new();

        self.ids.iter().for_each(|id| {
            unique_ids.insert(*id);
            occurrences.entry(id).and_modify(|o| *o += 1).or_insert(1);
        });

        let mut most_common_ids: Vec<usize> = unique_ids.into_iter().collect();

        most_common_ids
            .sort_by(|a, b| occurrences.get(b).unwrap().cmp(occurrences.get(a).unwrap()));

        most_common_ids
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn p1_basic_usecase() {
        let input = vec![
            "57".to_string(),
            "57".to_string(),
            "55".to_string(),
            "57".to_string(),
            "76".to_string(),
            "78".to_string(),
            "57".to_string(),
            "45".to_string(),
            "43".to_string(),
            "78".to_string(),
            "43".to_string(),
            "76".to_string(),
            "43".to_string(),
            "78".to_string(),
            "57".to_string(),
            "45".to_string(),
            "57".to_string(),
            "76".to_string(),
            "43".to_string(),
            "43".to_string(),
            "76".to_string(),
        ];
        assert_eq!(p1(&input), 186_276);
    }

    #[test]
    fn p2_basic_usecase() {
        let input = vec![
            "57".to_string(),
            "57".to_string(),
            "55".to_string(),
            "57".to_string(),
            "76".to_string(),
            "78".to_string(),
            "57".to_string(),
            "45".to_string(),
            "43".to_string(),
            "78".to_string(),
            "43".to_string(),
            "76".to_string(),
            "43".to_string(),
            "78".to_string(),
            "57".to_string(),
            "45".to_string(),
            "57".to_string(),
            "76".to_string(),
            "43".to_string(),
            "43".to_string(),
            "76".to_string(),
        ];
        assert_eq!(p2(&input), 193_050);
    }
}
