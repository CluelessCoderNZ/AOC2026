use std::fmt::{Debug, Formatter};
use nu_ansi_term::Color;
use strum::IntoEnumIterator;
use crate::Waypoint;

pub struct TravelLogItem {
    last_pos: Option<usize>,
    current_pos: usize
}

impl TravelLogItem {
    pub fn new(last_pos: Option<usize>, current_pos: usize) -> TravelLogItem {
        Self {
            last_pos,
            current_pos
        }
    }
}

impl Debug for TravelLogItem {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let visible_count = Waypoint::iter().count() * (self.current_pos + 1).div_ceil(Waypoint::iter().count());
        let path = Waypoint::iter()
            .cycle()
            .take(visible_count);

        for waypoint in path {
            write!(f, "{:?}", waypoint)?;
        }

        writeln!(f)?;

        for i in 0..=self.current_pos {
            if self.last_pos.is_some_and(|pos| i == pos) || self.current_pos == i {
                write!(f, "{}", Color::Blue.paint("^"))?;
            } else if self.last_pos.is_some_and(|pos| i > pos) && i < self.current_pos {
                write!(f, "{}", Color::White.paint("-"))?;
            } else {
                write!(f, " ")?;
            }
        }

        match self.last_pos {
            Some(pos) => write!(f, " Robot travels {}", self.current_pos-pos)?,
            None => write!(f, " Initial Robot Position")?
        }

        writeln!(f)?;

        Ok(())
    }
}