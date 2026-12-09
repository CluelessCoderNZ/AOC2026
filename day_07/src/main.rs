use regex::regex;
use std::collections::{HashMap, HashSet};
use std::fmt::{Display, Formatter};
use std::str::FromStr;
use whakatatare::Problem;
use whakatatare::common::grid::{Point2D, Vector2D};
use whakatatare::parser::{InputParser, SimpleLineInputParser};
use z3::Solver;
use z3::ast::Real;

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub enum Location {
    Named(String),
    X,
    Shovel
}

#[derive(Debug, Clone, PartialEq)]
pub enum LocationPosition {
    Relative(Vector2D, Location),
    Absolute(Point2D),
    Halfway(Location, Location)
}

#[derive(Debug, Clone, PartialEq)]
pub struct LocationInstruction {
    pub location: Location,
    pub position: LocationPosition
}

impl Display for Location {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Named(name) => write!(f, "{}", name),
            Self::X => write!(f, "X"),
            Self::Shovel => write!(f, "SHOVEL")
        }
    }
}

impl FromStr for Location {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "SHOVEL" => Ok(Location::Shovel),
            "X" => Ok(Location::X),
            _ => Ok(Location::Named(s.to_string()))
        }
    }
}

impl FromStr for LocationPosition {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if let Some(caps) = regex!(r"at (?<x>[-+]?\d+),(?<y>[-+]?\d+)").captures(s) {
            Ok(LocationPosition::Absolute(
                Point2D::new(
                    caps["x"].parse::<isize>().map_err(|_| ())?,
                    caps["y"].parse::<isize>().map_err(|_| ())?
                )
            ))
        } else if let Some(caps) = regex!(r"(?<x>[-+]?\d+),(?<y>[-+]?\d+) from (?<name>[A-Z]+)").captures(s) {
            Ok(LocationPosition::Relative(
                Vector2D::new(
                    caps["x"].parse::<isize>().map_err(|_| ())?,
                    caps["y"].parse::<isize>().map_err(|_| ())?
                ),
                caps["name"].parse::<Location>()?
            ))
        } else if let Some(caps) = regex!(r"between (?<a>[A-Z]+) and (?<b>[A-Z]+)").captures(s) {
            Ok(LocationPosition::Halfway(
                caps["a"].parse::<Location>()?,
                caps["b"].parse::<Location>()?
            ))
        } else {
            Err(())
        }
    }
}

impl FromStr for LocationInstruction {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if let Some(caps) = regex!(r"(?<name>[A-Z]+) is (?<position>.+)").captures(s) {
            Ok(LocationInstruction {
                location: caps["name"].parse::<Location>()?,
                position: caps["position"].parse::<LocationPosition>()?
            })
        } else {
            Err(())
        }
    }
}

#[derive(Debug, Clone)]
struct LocationInput(Vec<LocationInstruction>);

impl TryFrom<&str> for LocationInput {
    type Error = ();

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let parser = SimpleLineInputParser::default();
        let instructions = parser.parse_input(value).map_err(|_| ())?;

        Ok(LocationInput(instructions))
    }
}

struct LocationResolver {
    instructions: HashMap<Location, Vec<LocationInstruction>>,
}

impl LocationResolver {
    fn new(input: &LocationInput) -> Self {
        let mut instructions = HashMap::new();
        for instr in &input.0 {
            instructions.entry(instr.location.clone())
                .or_insert(Vec::new())
                .push(instr.clone());
        }

        let mut output = Self {
            instructions,
        };

        output
    }

    fn resolve(&mut self, location: Location) -> Option<Point2D> {
        self.resolve_recusive(location, &mut HashSet::new())
    }

    fn resolve_recusive(&mut self, location: Location, visited: &mut HashSet<Location>) -> Option<Point2D> {

        // Check for cycle
        if visited.contains(&location) {
            return None;
        }

        visited.insert(location.clone());

        let found = self.instructions.get(&location)
            .iter()
            .flat_map(|inst| inst.iter())
            .cloned()
            .collect::<Vec<_>>()
            .into_iter()
            .filter_map(|inst|
                match inst.position.clone() {
                    LocationPosition::Absolute(pos) => Some(pos),
                    LocationPosition::Relative(delta, relative) => {
                        self.resolve_recusive(relative, visited)
                            .map(|pos| pos + delta)
                    }
                    LocationPosition::Halfway(half_a, half_b) => {
                        let pos_a = self.resolve_recusive(half_a, visited);
                        let pos_b = self.resolve_recusive(half_b, visited);

                        pos_a.zip(pos_b)
                            .map(|(pos_a, pos_b)| Point2D::new(
                                (pos_a.x + pos_b.x) / 2,
                                (pos_a.y + pos_b.y) / 2,
                            ))
                    }
                }
            ).next();

        found
    }

    fn get_all_locations(&self) -> HashSet<Location> {
        self.instructions.values().flatten().map(
            |inst| {
                match &inst.position {
                    LocationPosition::Relative(_, rel) => vec![inst.location.clone(), rel.clone()],
                    LocationPosition::Absolute(_) => vec![inst.location.clone()],
                    LocationPosition::Halfway(a, b) => vec![inst.location.clone(), a.clone(), b.clone()],
                }
            }
        ).flatten().collect()
    }

    fn resolve_sys_eq(&self, target: Location) -> Option<Point2D> {
        let consts = self.get_all_locations()
            .into_iter()
            .map(|loc|
                (
                    loc.clone(),
                    (
                        Real::fresh_const(format!("{}.X", loc).as_str()),
                        Real::fresh_const(format!("{}.Y", loc).as_str())
                    )
                )
            ).collect::<HashMap<_, _>>();

        let solver = Solver::new();

        for inst in self.instructions.values().flatten() {
            match &inst.position {
                LocationPosition::Absolute(pos) => {
                    solver.assert(consts[&inst.location].0.eq(Real::from_rational(pos.x as i64, 1)));
                    solver.assert(consts[&inst.location].1.eq(Real::from_rational(pos.y as i64, 1)));
                },
                LocationPosition::Relative(delta, relative) => {
                    solver.assert(consts[&inst.location].0.eq(&consts[relative].0 + Real::from_rational(delta.x as i64, 1)));
                    solver.assert(consts[&inst.location].1.eq(&consts[relative].1 + Real::from_rational(delta.y as i64, 1)))
                },
                LocationPosition::Halfway(half_a, half_b) => {
                    solver.assert((Real::from_rational(2, 1) * &consts[&inst.location].0).eq((&consts[half_a].0 + &consts[half_b].0)));
                    solver.assert((Real::from_rational(2, 1) * &consts[&inst.location].1).eq((&consts[half_a].1 + &consts[half_b].1)));
                }
            }
        }

        solver.solutions([&consts[&target].0, &consts[&target].1], true)
            .map(|solution| Point2D::new(solution[0].approx_f64() as isize, solution[1].approx_f64() as isize))
            .next()
    }
}

fn part_one(input: LocationInput) -> Point2D {
    let mut resolver = LocationResolver::new(&input);
    let shovel_pos = resolver.resolve(Location::Shovel).unwrap();

    shovel_pos
}

fn part_two(input: LocationInput) -> Point2D {
    let resolver = LocationResolver::new(&input);
    let x_pos = resolver.resolve_sys_eq(Location::X).unwrap();

    x_pos
}

fn main() {
    let problem_one = Problem::new("Day 07 - Part One")
        .named_example("Example", include_str!("example"), Point2D::new(10185,13797))
        .named_input("Input", include_str!("input"))
        .solution(part_one);

    let problem_two = Problem::new("Day 07 - Part Two")
        .named_input("Input", include_str!("input"))
        .solution(part_two);

    problem_one.solve();
    problem_two.solve();
}
