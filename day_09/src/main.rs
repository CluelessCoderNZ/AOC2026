use std::collections::HashSet;
use strum::IntoEnumIterator;
use std::fmt::{Debug, Display};
use std::hash::Hash;
use nu_ansi_term::Color;
use tracing::{info, trace};
use whakatatare::common::grid::{CardinalDirection, Direction, Grid2D, Grid2DHighlight, Grid2DParser, Point2D};
use whakatatare::parser::InputParser;
use whakatatare::Problem;


#[derive(Default)]
struct DisjointSet<T: Eq + Hash> {
    sets: Vec<HashSet<T>>,
}

impl<T: Eq + Hash> DisjointSet<T> {
    fn len(&self) -> usize {
        self.sets.iter().map(|set| set.len()).sum()
    }

    fn is_joined(&self, a: &T, b: &T) -> bool {
        self.sets
            .iter()
            .any(|set| set.contains(a) && set.contains(b))
    }

    fn contains(&self, item: &T) -> bool {
        self.sets.iter().any(|set| set.contains(item))
    }

    fn add(&mut self, item: T) {
        if !self.contains(&item) {
            self.sets.push(HashSet::from([item]));
        }
    }

    fn join(&mut self, a: T, b: T) {
        let set_a = self.sets.iter().position(|set| set.contains(&a));
        let set_b = self.sets.iter().position(|set| set.contains(&b));

        match (set_a, set_b) {
            (Some(a), Some(b)) => {
                // Already joined
                if a == b {
                    return;
                }

                let (dest_index, src_index) = if self.sets[a].len() >= self.sets[b].len() {
                    (a, b)
                } else {
                    (b, a)
                };

                {
                    let [dest, src] =self.sets.get_disjoint_mut([dest_index, src_index]).unwrap();
                    dest.extend(src.drain());
                }

                self.sets.remove(src_index);
            },
            (Some(a), None) => {
                self.sets[a].insert(b);
            },
            (None, Some(b)) => {
                self.sets[b].insert(a);
            },
            (None, None) => {
                self.sets.push(HashSet::from([a, b]));
            }
        }
    }
}


trait Printable {
    fn print_time(&self) -> usize;
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Trace {
    Vertical,
    Horizontal,
    CornerBottomRight,
    CornerBottomLeft,
    CornerTopRight,
    CornerTopLeft,
}

impl TryFrom<(CardinalDirection, CardinalDirection)> for Trace {
    type Error = ();

    fn try_from(value: (CardinalDirection, CardinalDirection)) -> Result<Self, Self::Error> {
        match value {
            (CardinalDirection::N, CardinalDirection::S) => Ok(Trace::Vertical),
            (CardinalDirection::S, CardinalDirection::N) => Ok(Trace::Vertical),
            (CardinalDirection::E, CardinalDirection::W) => Ok(Trace::Horizontal),
            (CardinalDirection::W, CardinalDirection::E) => Ok(Trace::Horizontal),
            (CardinalDirection::N, CardinalDirection::W) => Ok(Trace::CornerTopLeft),
            (CardinalDirection::W, CardinalDirection::N) => Ok(Trace::CornerTopLeft),
            (CardinalDirection::S, CardinalDirection::W) => Ok(Trace::CornerBottomLeft),
            (CardinalDirection::W, CardinalDirection::S) => Ok(Trace::CornerBottomLeft),
            (CardinalDirection::N, CardinalDirection::E) => Ok(Trace::CornerTopRight),
            (CardinalDirection::E, CardinalDirection::N) => Ok(Trace::CornerTopRight),
            (CardinalDirection::S, CardinalDirection::E) => Ok(Trace::CornerBottomRight),
            (CardinalDirection::E, CardinalDirection::S) => Ok(Trace::CornerBottomRight),
            _ => Err(())
        }
    }
}

impl Into<(CardinalDirection, CardinalDirection)> for Trace {
    fn into(self) -> (CardinalDirection, CardinalDirection) {
        match self {
            Trace::Vertical => (CardinalDirection::N, CardinalDirection::S),
            Trace::Horizontal => (CardinalDirection::E, CardinalDirection::W),
            Trace::CornerBottomRight => (CardinalDirection::S, CardinalDirection::E),
            Trace::CornerBottomLeft => (CardinalDirection::S, CardinalDirection::W),
            Trace::CornerTopRight => (CardinalDirection::N, CardinalDirection::E),
            Trace::CornerTopLeft => (CardinalDirection::N, CardinalDirection::W),
        }
    }
}

impl Printable for Trace {
    fn print_time(&self) -> usize {
        match self {
            Trace::Vertical => 2,
            Trace::Horizontal => 3,
            Trace::CornerBottomRight => 5,
            Trace::CornerBottomLeft => 7,
            Trace::CornerTopRight => 11,
            Trace::CornerTopLeft => 13
        }
    }
}

impl Trace {
    fn connects(&self, dir: CardinalDirection) -> bool {
        let rev = dir.reverse();
        let dirs: (CardinalDirection, CardinalDirection) = (*self).into();

        dirs.0 == rev || dirs.1 == rev
    }
}

#[derive(Default, Clone, Copy, PartialEq, Eq, Hash)]
enum PCBCell {
    #[default]
    Damaged,
    Obstacle,
    Trace(Trace)
}

impl TryFrom<char> for PCBCell {
    type Error = ();

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '#' => Ok(PCBCell::Obstacle),
            '.' => Ok(PCBCell::Damaged),
            '|' => Ok(PCBCell::Trace(Trace::Vertical)),
            '-' => Ok(PCBCell::Trace(Trace::Horizontal)),
            'F' => Ok(PCBCell::Trace(Trace::CornerBottomRight)),
            '7' => Ok(PCBCell::Trace(Trace::CornerBottomLeft)),
            'L' => Ok(PCBCell::Trace(Trace::CornerTopRight)),
            'J' => Ok(PCBCell::Trace(Trace::CornerTopLeft)),
            _ => Err(())
        }
    }
}

impl Display for PCBCell {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let bg = Color::Green;
        match self {
            PCBCell::Damaged => write!(f, "{}", Color::LightGreen.on(bg).paint(" ")),
            PCBCell::Obstacle => write!(f, "{}", Color::White.on(bg).paint("#")),
            PCBCell::Trace(trace) => {
                let trace_colour = Color::Yellow.on(bg);

                match trace {
                    Trace::Vertical => write!(f, "{}", trace_colour.paint("│")),
                    Trace::Horizontal => write!(f, "{}", trace_colour.paint("─")),
                    Trace::CornerBottomRight => write!(f, "{}", trace_colour.paint("┌")),
                    Trace::CornerBottomLeft => write!(f, "{}", trace_colour.paint("┐")),
                    Trace::CornerTopRight => write!(f, "{}", trace_colour.paint("└")),
                    Trace::CornerTopLeft => write!(f, "{}", trace_colour.paint("┘")),
                }
            }
        }
    }
}

impl Printable for PCBCell {
    fn print_time(&self) -> usize {
        match self {
            PCBCell::Trace(trace) => trace.print_time(),
            _ => 0
        }
    }
}

#[derive(Clone)]
struct Mainboard(Grid2D<PCBCell>);

impl TryFrom<&str> for Mainboard {
    type Error = ();
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let parser = Grid2DParser::default();
        let grid = parser.parse_input(value).map_err(|_| ())?;

        Ok(Mainboard(grid))
    }
}

impl Debug for Mainboard {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl Printable for Mainboard {
    fn print_time(&self) -> usize {
        self.0.element_iter()
            .map(|(cell, point)| {
                let pos_factor = (1 + point.y + point.x * 1000) as usize;
                cell.print_time() * pos_factor
            }).sum()
    }
}

impl Mainboard {

    pub fn check_dirs(&self, point: Point2D) -> Vec<(CardinalDirection, Option<Trace>)> {
        if let Some(PCBCell::Trace(trace)) = self.0.get(point) {
            let dirs: (CardinalDirection, CardinalDirection) = (*trace).into();
            return vec![(dirs.0, Some(*trace)), (dirs.1, Some(*trace))];
        }

        CardinalDirection::iter()
            .map(move |dir| (dir, point + dir.delta()))
            .filter_map(move |(dir, point)| match self.0.get(point) {
                Some(PCBCell::Damaged) => Some((dir, None)),
                Some(PCBCell::Trace(trace)) => if trace.connects(dir) {
                    Some((dir, Some(*trace)))
                } else {
                    None
                },
                _ => None,
            }).collect()
    }

    pub fn connect_dirs(&self, point2d: Point2D) -> Vec<(CardinalDirection, Trace)> {
        self.check_dirs(point2d)
            .into_iter()
            .filter_map(|(dir, trace)| trace.map(|trace| (dir, trace)))
            .collect()
    }

    pub fn check_fix_for(&self, point: Point2D) -> Option<Trace> {
        if !matches!(self.0.get(point), Some(PCBCell::Damaged)) {
            return None;
        }

        let open_dirs: Vec<_> = self.check_dirs(point);
        let trace_dirs = open_dirs.iter()
            .filter(|(_, trace)| trace.is_some())
            .cloned().collect::<Vec<_>>();

        let viable_dirs = if trace_dirs.len() == 2 {
            Some((trace_dirs[0].0, trace_dirs[1].0))
        } else if open_dirs.len() == 2 {
            Some((open_dirs[0].0, open_dirs[1].0))
        } else {
            None
        }?;

        Trace::try_from(viable_dirs).ok()
    }

    pub fn find_fixes(&self) -> Vec<(Point2D, Trace)> {
        let mut fixes = Vec::new();

        for point in self.0.point_iter() {
            if let Some(trace) = self.check_fix_for(point) {
                fixes.push((point, trace));
            }
        }

        fixes
    }

    pub fn partial_repair(&mut self) -> usize {
        let fixes = self.find_fixes();
        let fix_count = fixes.len();

        for (point, trace) in fixes {
            let cell = self.0.get_mut(point).unwrap();
            *cell = PCBCell::Trace(trace);
        }

        fix_count
    }

    pub fn repeated_partial_repair(&mut self) {
        loop {
            trace!(partial_repair=?self);
            let fix_count = self.partial_repair();

            if fix_count == 0 {
                return;
            }
        }
    }


    fn calculate_disjoint_set(&self) -> DisjointSet<Point2D> {
        let mut sets = DisjointSet::default();

        for point in self.0.point_iter() {
            let connected_dirs = self.connect_dirs(point);
            for (dir, _) in connected_dirs {
                let dir_point = point + dir.delta();
                sets.join(point, dir_point);
            }
        }

        sets
    }

    fn find_disjoint_fix_at(
        &self,
        point: Point2D,
        sets: &DisjointSet<Point2D>
    ) -> Option<Trace> {
        if !matches!(self.0.get(point), Some(PCBCell::Damaged)) {
            return None;
        }

        let (trace_dirs, any_dirs): (Vec<_>, Vec<_>) = self
            .check_dirs(point)
            .into_iter()
            .partition(|(_, trace)| trace.is_some());

        let mut any_dirs = any_dirs
            .into_iter()
            .map(|(dir, _)| dir)
            .collect::<Vec<_>>();

        // Cannot solve without some start
        if trace_dirs.len() != 1 {
            return None
        };
        let trace_dir = trace_dirs.into_iter().next().unwrap().0;
        let trace_point = point + trace_dir.delta();

        any_dirs.retain(|maybe_dir| {
            let maybe_point = point + maybe_dir.delta();
            !sets.is_joined(&trace_point, &maybe_point)
        });

        if any_dirs.len() == 1 {
            return Trace::try_from((trace_dir, any_dirs[0])).ok();
        }

        None
    }

    pub fn find_disjoint_fixes(&self, sets: &DisjointSet<Point2D>) -> Vec<(Point2D, Trace)> {
        let mut fixes = Vec::new();

        for point in self.0.point_iter() {
            if let Some(trace) = self.find_disjoint_fix_at(point, sets) {
                fixes.push((point, trace));
            }
        }

        fixes
    }

    fn disjoint_repair(&mut self) -> usize {
        let sets = self.calculate_disjoint_set();

        let fixes = self.find_disjoint_fixes(&sets);
        let fix_count = fixes.len();

        for (point, trace) in fixes {
            let cell = self.0.get_mut(point).unwrap();
            *cell = PCBCell::Trace(trace);
        }

        fix_count
    }

    fn log_connections(&self) {
        let mut open_highlighter = Grid2DHighlight::new(&self.0);
        let mut trace_highligher = Grid2DHighlight::new(&self.0);
        for point in self.0.point_iter() {
            if !matches!(self.0.get(point), Some(PCBCell::Damaged)) {
                continue;
            }

            let open_dirs: Vec<_> = self.check_dirs(point);
            let trace_dirs = self.connect_dirs(point);

            open_highlighter.highlights.insert(point.clone(), open_dirs.len().to_string());
            trace_highligher.highlights.insert(point.clone(), trace_dirs.len().to_string());
        }

        trace!(trace_connect_count=%trace_highligher);
        trace!(connect_count=%open_highlighter);
    }

    pub fn complete_full_repair_disjoint(&mut self) {
        self.repeated_partial_repair();

        loop {
            self.log_connections();
            trace!(complete_repair=?self);
            let fix_count = self.partial_repair() + self.disjoint_repair();
            info!(fix_count);

            if fix_count == 0 {
                return;
            }
        }
    }
}

fn part_one(board: Mainboard) -> usize {
    let mut fixed_board = board.clone();
    fixed_board.repeated_partial_repair();

    fixed_board.print_time()
}

fn part_two_disjoint(board: Mainboard) -> usize {
    let mut fixed_board = board.clone();
    fixed_board.complete_full_repair_disjoint();

    fixed_board.print_time()
}

fn main() {
    let problem_one = Problem::new("Day Nine - Part One")
        .named_example("Small", include_str!("example_small"), 50104)
        .named_example("Medium", include_str!("example_medium"), 290521)
        .named_example("Large", include_str!("example_large"), 1853455)
        .named_input("Input", include_str!("input"))
        .solution(part_one);

    let problem_two = Problem::new("Day Nine - Part Two")
        .named_example("Small", include_str!("example_small"), 50104)
        .named_example("Medium", include_str!("example_medium"), 662985)
        .named_example("Medium(R)", include_str!("example_medium_repaired"), 662985)
        .named_example("Large", include_str!("example_large"), 2663193)
        .named_example("Large(R)", include_str!("example_large_repaired"), 2663193)
        .named_input("Input", include_str!("input"))
        .solution(part_two_disjoint);

    problem_one.solve();
    problem_two.solve();
}
