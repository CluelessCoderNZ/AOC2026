use std::collections::HashMap;
use std::fmt::Debug;
use iter_tools::Itertools;
use whakatatare::parser::{InputParser, SimpleLineInputParser};
use whakatatare::problem::Problem;

#[derive(Clone, PartialEq)]
struct ContainerTriple([u32; 3]);

impl ContainerTriple {
    fn product(&self) -> u32 {
        self.0.iter().product()
    }
}

impl Debug for ContainerTriple {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {}, {}) = {}", &self.0[0], &self.0[1], &self.0[2], self.product())
    }
}

#[derive(Debug, Clone)]
struct ContainerManifest(Vec<u32>);

impl TryFrom<&str> for ContainerManifest {
    type Error = anyhow::Error;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let parser = SimpleLineInputParser::default();
        Ok(ContainerManifest(parser.parse_input(value)?))
    }
}

fn calculate_sorted_count(manifest: ContainerManifest) -> Vec<(u32, isize)> {
    let mut count_map: HashMap<u32, isize> = HashMap::new();

    for id in manifest.0.iter() {
        let count = count_map.entry(*id).or_default();
        *count += 1;
    }

    let sorted_counts = count_map
        .into_iter()
        .sorted_by_key(|(_, count)| -count)
        .collect::<Vec<_>>();

    sorted_counts
}

fn part_one(manifest: ContainerManifest) -> ContainerTriple {
    let sorted_counts = calculate_sorted_count(manifest);

    ContainerTriple([
        sorted_counts[0].0,
        sorted_counts[1].0,
        sorted_counts[2].0,
    ])
}

fn part_two(manifest: ContainerManifest) -> ContainerTriple {
    let mut sorted_counts = calculate_sorted_count(manifest);
    sorted_counts.reverse();

    ContainerTriple([
        sorted_counts[0].0,
        sorted_counts[1].0,
        sorted_counts[2].0,
    ])
}


fn main() {
    Problem::new("Day One - Part One")
        .named_example(
            "Example",
            include_str!("example"),
            ContainerTriple([57, 43, 76])
        )
        .named_input("Input", include_str!("input"))
        .solution(part_one)
        .solve();

    Problem::new("Day One - Part Two")
        .named_example(
            "Example",
            include_str!("example"),
            ContainerTriple([55, 45, 78])
        )
        .named_input("Input", include_str!("input"))
        .solution(part_two)
        .solve();

}
