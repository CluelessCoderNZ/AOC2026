use strum::IntoEnumIterator;
use std::fmt::{Debug, Display, Formatter};
use nu_ansi_term::Color;
use petgraph::prelude::EdgeRef;
use petgraph::visit::EdgeFiltered;
use tracing::trace;
use whakatatare::common::grid::{CardinalDirection, Direction, Grid2D, Grid2DHighlight, Grid2DParser, Point2D};
use whakatatare::parser::InputParser;
use whakatatare::Problem;

#[derive(Default, Clone, Eq, PartialEq)]
enum Cell {
    #[default]
    Path,
    Crystal,
    Robot,
    Shelter
}

impl TryFrom<char> for Cell {
    type Error = ();

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '.' => Ok(Cell::Path),
            '#' => Ok(Cell::Crystal),
            '@' => Ok(Cell::Robot),
            'S' => Ok(Cell::Shelter),
            _ => Err(())
        }
    }
}

impl Display for Cell {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Cell::Path => write!(f, "{}", Color::DarkGray.paint(".")),
            Cell::Crystal => write!(f, "{}", Color::LightCyan.paint("#")),
            Cell::Robot => write!(f, "{}", Color::LightRed.paint("@")),
            Cell::Shelter => write!(f, "{}", Color::Blue.paint("S")),
        }
    }
}

#[derive(Clone)]
struct Input(Vec<Grid2D<Cell>>);

impl TryFrom<&str> for Input {
    type Error = ();

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let grids = value.split("\n\n")
            .map(|input| Grid2DParser::default().parse_input(input))
            .collect::<Result<Vec<_>, _>>()
            .map_err(|_| ())?;

        Ok(Input(grids))
    }
}

impl Debug for Input {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        for grid in self.0.iter() {
            writeln!(f, "{}\n", grid)?;
        }

        Ok(())
    }
}

fn log_robot_path(grid: &Grid2D<Cell>, paths: Vec<Vec<Point2D>>) {
    let starts = paths.first().unwrap().clone();

    for points in paths {
        let mut highlighter = Grid2DHighlight::new(grid);
        for start in starts.iter() {
            highlighter.highlights.insert(*start, format!("{}", Cell::Path));
        }

        for point in points.iter() {
            highlighter.highlights.insert(*point, format!("{}", Cell::Robot));
        }

        trace!(robot_path=%highlighter);
    }
}

fn part_one(input: Input) -> usize {
    let mut product = 1;
    for (index, grid) in input.0.iter().enumerate() {
        let mut sum = 0;
        for (_, robot) in grid.element_iter_filtered(&Cell::Robot) {
            let graph = EdgeFiltered::from_fn(
                grid.graph::<CardinalDirection>(),
                |edge| *edge.target_element() != Cell::Crystal
            );

            let result = petgraph::algo::astar(
                &graph,
                robot,
                |node| grid.get(node) == Some(&Cell::Shelter),
                |edge| *edge.weight(),
                |_| 0
            ).unwrap();

            trace!(robot_path_len=?(index, result.0));
            log_robot_path(grid, result.1.into_iter().map(|point| vec![point]).collect());
            sum += result.0;
        }

        trace!(robot_path_sum=?(index, sum));
        product *= sum;
    }

    product
}

fn part_two(input: Input) -> usize {
    let mut product = 1;
    for (index, grid) in input.0.iter().enumerate() {
        let robot_initial_position: Vec<Point2D> = grid.element_iter_filtered(&Cell::Robot)
            .map(|(_, pos)| pos)
            .collect();
        let shelters: Vec<Point2D> = grid.element_iter_filtered(&Cell::Shelter)
            .map(|(_, pos)| pos)
            .collect();

        let result: Option<(_, usize)> = pathfinding::prelude::astar(
            &robot_initial_position,
            |robots| {
                CardinalDirection::iter()
                .filter_map(move |dir| {
                    let robot_update = robots.iter().map(
                        move |point| {
                            let new_point = *point + dir.delta();
                            let new_element = grid.get(new_point);
                            if new_element == None || new_element == Some(&Cell::Crystal) {
                                *point // Don't move
                            } else {
                                new_point
                            }
                        }
                    ).collect::<Vec<Point2D>>();

                    if robot_update == *robots {
                        None
                    } else {
                        Some((robot_update, 1))
                    }
                }).collect::<Vec<_>>()
            },
            |robots| {
                robots.iter().zip(shelters.iter()).map(
                    |(robot, shelter)| {
                        let vector = *shelter - *robot;
                        (vector.x.abs() + vector.y.abs()) as usize
                    }
                ).max().unwrap()
            },
            |robots| {
                robots.iter().all(|node| grid.get(*node) == Some(&Cell::Shelter))
            }
        );

        let result = result.unwrap();
        let sum = result.0.len() - 1;
        trace!(robot_path_sum=?(index, sum));
        log_robot_path(grid, result.0);
        product *= sum;
    }

    product
}

fn main() {
    let problem_one = Problem::new("Day Ten - Part One")
        .named_example("Example", include_str!("example"), 48384)
        .named_input("Input", include_str!("input"))
        .solution(part_one);

    let problem_two = Problem::new("Day Ten - Part Two")
        .named_example("Example", include_str!("example"), 21*16*34)
        .named_input("Input", include_str!("input"))
        .solution(part_two);

    problem_one.solve();
    problem_two.solve();
}
