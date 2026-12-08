use iter_tools::Itertools;
use std::collections::{HashMap, VecDeque};
use std::str::FromStr;
use whakatatare::Problem;
use whakatatare::common::grid::{Grid2D, Point2D};
use whakatatare::parser::{InputParser, SimpleLineInputParser};

#[derive(Debug, Clone)]
struct InstructionLine {
    target: u32,
    connections: Vec<u32>,
}

impl FromStr for InstructionLine {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (lhs, rhs) = s.split_once('-').ok_or(())?;

        let target = lhs.parse::<u32>().map_err(|_| ())?;
        let connections = rhs.split(',')
            .map(|token| token.parse::<u32>().map_err(|_| ()))
            .collect::<Result<Vec<_>, ()>>()?;

        Ok(Self {
            target,
            connections
        })
    }
}

#[derive(Debug, Clone)]
struct InstructionManual(Vec<InstructionLine>);

struct Graph {
    connections: HashMap<u32, Vec<u32>>
}

impl From<InstructionManual> for Graph {
    fn from(instructions: InstructionManual) -> Self {
        let mut connections = HashMap::new();

        for line in instructions.0 {
            for connection in line.connections {
                // Connection are undirected
                connections.entry(line.target)
                    .or_insert(Vec::new())
                    .push(connection);

                connections.entry(connection)
                    .or_insert(Vec::new())
                    .push(line.target);
            }
        }

        Self {
            connections
        }
    }
}

impl Graph {
    fn min_dist_to_nodes(&self, start_nodes: Vec<u32>) -> HashMap<u32, usize> {
        let mut queue = VecDeque::new();
        let mut visited = HashMap::new();

        for node in start_nodes {
            queue.push_back((node, 0));
        }

        while let Some((node, depth)) = queue.pop_front() {
            if visited.contains_key(&node) {
                continue;
            }
            visited.insert(node, depth);

            if let Some(connect) = self.connections.get(&node) {
                for neighbour in connect {
                    queue.push_back((*neighbour, depth + 1));
                }
            }
        }

        visited
    }

    fn dist_to_edge(&self) -> HashMap<u32, usize> {
        self.min_dist_to_nodes(self.get_edge_nodes().collect())
    }

    fn get_corner_nodes(&self) -> impl Iterator<Item = u32> {
        self.connections
            .iter()
            .filter(|(_, connect)| connect.len() == 2)
            .map(|(node, _)| *node)
    }

    fn get_edge_nodes(&self) -> impl Iterator<Item = u32> {
        self.connections
            .iter()
            .filter(|(_, connect)| connect.len() < 4)
            .map(|(node, _)| *node)
    }

    fn get_edge(&self, corner: u32, dir_node: u32) -> impl Iterator<Item = u32> {
        let mut prev = None;
        let mut next = Some(corner);

        std::iter::from_fn(move || {
            let current = next?;

            next = if current == corner {
                Some(dir_node)
            } else {
                let connect = self.connections.get(&current)?;
                if connect.len() == 2 {
                    None // Reached other corner
                } else {
                    connect.iter()
                        .cloned()
                        .filter(|node| prev.is_none_or(|prev| prev != *node))
                        .filter(|node| self.connections.get(node).unwrap().len() < 4)
                        .next()
                }
            };

            prev = Some(current);
            Some(current)
        })
    }

    fn as_grid(&self, top_left: u32, flip: bool) -> Grid2D<u32> {
        let axis_a: Vec<u32> = self.get_edge(
            top_left,
            self.connections.get(&top_left).unwrap()[0]
        ).collect();
        let axis_b: Vec<u32> = self.get_edge(
            top_left,
            self.connections.get(&top_left).unwrap()[1]
        ).collect();

        let (axis_a, axis_b) = if flip {
            (axis_b, axis_a)
        } else {
            (axis_a, axis_b)
        };

        let mut grid = Grid2D::new(
            axis_a.len() as isize,
            axis_b.len() as isize,
            u32::MAX
        );

        let axis_a_dist = self.min_dist_to_nodes(axis_a);
        let axis_b_dist = self.min_dist_to_nodes(axis_b);

        for node in self.connections.keys() {
            let point = Point2D::new(
                *axis_a_dist.get(node).unwrap() as isize,
                *axis_b_dist.get(node).unwrap() as isize
            );

            let element = grid.get_mut(point).unwrap();
            *element = *node;
        }

        grid
    }
}

impl TryFrom<&str> for InstructionManual {
    type Error = ();

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let parser = SimpleLineInputParser::default();

        let lines = parser.parse_input(value).map_err(|_| ())?;

        Ok(InstructionManual(lines))
    }
}

fn part_one(manual: InstructionManual) -> u32 {
    let graph: Graph = manual.into();
    graph.dist_to_edge().iter()
        .max_by_key(|(_, depth)| *depth)
        .map(|(node, _)| *node)
        .unwrap()
}

fn part_two(manual: InstructionManual) -> Option<Point2D> {
    let graph: Graph = manual.into();

    let pin_target = [
        Point2D::new(47, 30),
        Point2D::new(29, 59),
        Point2D::new(56, 35)
    ];

    for corner in graph.get_corner_nodes() {
        for flipped in [false, true] {
            let grid = graph.as_grid(corner, flipped);

            let pin_source = [
                grid.element_iter_filtered(&1).map(|(_, point)| point).next().unwrap(),
                grid.element_iter_filtered(&2).map(|(_, point)| point).next().unwrap(),
                grid.element_iter_filtered(&3).map(|(_, point)| point).next().unwrap(),
            ];

            let offset_result = pin_source.iter()
                .zip(pin_target.iter())
                .map(|(source, target)| *target - *source)
                .all_equal_value();

            if offset_result.is_err() {
                continue;
            }

            let offset = offset_result.unwrap();
            let query_source = grid.element_iter_filtered(&2026)
                .map(|(_, point)| point).next().unwrap();
            return Some(query_source + offset);
        }
    }

    None
}

fn main() {
    let problem_one = Problem::new("Day Six - Part One")
        .named_example("Example", include_str!("example"),  6)
        .named_input("Input", include_str!("input"))
        .solution(part_one);

    let problem_two = Problem::new("Day Six - Part Two")
        .named_input("Input", include_str!("input"))
        .solution(part_two);

    problem_one.solve();
    problem_two.solve();
}
