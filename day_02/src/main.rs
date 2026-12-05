use std::fmt::{Debug, Formatter};
use itertools::Itertools;
use nu_ansi_term::Color;
use strum::IntoEnumIterator;
use strum_macros::EnumIter;
use tracing::{info, trace};
use whakatatare::problem::Problem;

mod util;
use util::TravelLogItem;

#[derive(EnumIter, Copy, Clone, PartialEq, Eq)]
pub enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet
}

impl Waypoint {
    pub fn max_start_dist(self) -> usize {
        match self {
            Waypoint::Red => 6,
            Waypoint::Orange => 1,
            Waypoint::Yellow => 2,
            Waypoint::Green => 3,
            Waypoint::Blue => 4,
            Waypoint::Violet => 5
        }
    }
}

impl TryFrom<char> for Waypoint {
    type Error = ();

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Waypoint::Red),
            'o' => Ok(Waypoint::Orange),
            'y' => Ok(Waypoint::Yellow),
            'g' => Ok(Waypoint::Green),
            'b' => Ok(Waypoint::Blue),
            'v' => Ok(Waypoint::Violet),
            _ => Err(())
        }
    }
}

impl Debug for Waypoint {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let char = match self {
            Waypoint::Red => Color::LightRed.paint("r"),
            Waypoint::Orange => Color::Rgb(255, 165, 0).paint("o"),
            Waypoint::Yellow => Color::LightYellow.paint("y"),
            Waypoint::Green => Color::LightGreen.paint("g"),
            Waypoint::Blue => Color::LightBlue.paint("b"),
            Waypoint::Violet => Color::LightPurple.paint("v")
        };

        write!(f, "{}", char)
    }
}

#[derive(Clone)]
struct Program(Vec<Waypoint>);

impl TryFrom<&str> for Program {
    type Error = ();

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let waypoints = value
            .chars()
            .map(|char| Waypoint::try_from(char))
            .collect::<Result<Vec<_>, Self::Error>>()?;

        Ok(Program(waypoints))
    }
}

impl Debug for Program {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for waypoint in &self.0 {
            write!(f, "{:?}", waypoint)?;
        }

        Ok(())
    }
}

fn part_one(program: Program) -> usize {
    let mut path = Waypoint::iter()
        .cycle().enumerate();

    let mut current_pos = 0;

    path.next();
    for target in program.0 {
        let next_pos = path
            .find(|(_, waypoint)| *waypoint == target)
            .map(|(i, _)| i)
            .unwrap(); // Because of the cycle we know that it will be found.

        let last_pos = Some(current_pos);
        current_pos = next_pos;

        let travel_log = TravelLogItem::new(last_pos, current_pos);
        trace!(?travel_log)
    }

    current_pos
}

fn part_two(program: Program) -> usize {
    let sorted_waypoints = program.0
        .into_iter()
        .sorted_by_key(|waypoint| waypoint.max_start_dist())
        .rev()
        .collect();
    let max_program = Program(sorted_waypoints);
    info!(?max_program);

    part_one(max_program)
}

fn main() {
    let problem_one = Problem::new("Day Two - Part One")
        .example("obbvb", 16)
        .example("roygbv", 11)
        .example("vbgyor", 30)
        .example("vvvvvv", 35)
        .named_input("Input", include_str!("input"))
        .solution(part_one);

    let problem_two = Problem::new("Day Two - Part Two")
        .example("rybryb", 32)
        .example("vrvbvg", 33)
        .example("groovyyoyo", 55)
        .example("roygbvroygbvroygbv", 103)
        .named_input("Input", include_str!("input"))
        .solution(part_two);

    problem_one.solve();
    problem_two.solve();
}
