use std::collections::{HashMap, HashSet};
use std::fmt::Debug;
use std::iter::repeat_n;
use std::str::FromStr;
use iter_tools::Itertools;
use regex::regex;
use tracing::trace;
use whakatatare::Problem;

#[derive(Clone, Copy)]
pub enum Button {
    Append(i32),
    Multiply(i32),
    Divide(i32),
    Replace(i32, i32),
    Octal,
    Remove
}


impl Button {
    fn iter_digits(value: i32) -> impl Iterator<Item = i32> {
        let digit_count = if value == 0 {
            1
        } else {
            value.abs().ilog10() + 1
        };

        (0..digit_count)
            .map(move |i| (value / 10i32.pow(i)) % 10)
    }

    pub fn apply(&self, value: i32) -> i32 {
        match self {
            Button::Append(item) => {
                value * 10 + item
            }
            Button::Remove => {
                value / 10
            }
            Button::Multiply(multiplier) => {
                value * multiplier
            }
            Button::Divide(divisor) => {
                value / divisor
            }
            Button::Replace(src_digit, dest_digit) => {
                Self::iter_digits(value)
                    .enumerate()
                    .map(|(i, digit)| {
                        let new_digit = if digit == *src_digit {
                            *dest_digit
                        } else {
                            digit
                        };

                        new_digit * 10i32.pow(i as u32)
                    }).sum()
            }
            Button::Octal => {
                let mut remainder = value;
                let mut output = 0;
                let mut i = 0;

                while remainder != 0 {
                    output += (remainder % 8) * 10i32.pow(i as u32);

                    remainder /= 8;
                    i += 1;
                }

                output
            }
        }
    }
}

impl FromStr for Button {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if let Some(caps) = &regex!(r"\[(?<val>\d+)\]").captures(s) {
            Ok(Self::Append(caps[1].parse().map_err(|_| ())?))
        } else if let Some(caps) = &regex!(r"\[\*(?<val>\d+)\]").captures(s) {
            Ok(Self::Multiply(caps[1].parse().map_err(|_| ())?))
        } else if let Some(caps) = &regex!(r"\[/(?<val>\d+)\]").captures(s) {
            Ok(Self::Divide(caps[1].parse().map_err(|_| ())?))
        } else if let Some(caps) = &regex!(r"\[(?<src>\d+)->(?<dest>\d+)\]").captures(s) {
            Ok(Self::Replace(
                caps[1].parse().map_err(|_| ())?,
                caps[2].parse().map_err(|_| ())?
            ))
        } else if let Some(_) = &regex!(r"\[oct\]").find(s) {
            Ok(Self::Octal)
        } else if let Some(_) = &regex!(r"\[bksp\]").find(s) {
            Ok(Self::Remove)
        } else {
            Err(())
        }
    }
}

impl Debug for Button {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Button::Append(val) => write!(f, "[{:?}]", val),
            Button::Multiply(val) => write!(f, "[*{:?}]", val),
            Button::Divide(val) => write!(f, "[/{:?}]", val),
            Button::Replace(src, dest) => write!(f, "[{:?}->{:?}]", src, dest),
            Button::Octal => write!(f, "[oct]"),
            Button::Remove => write!(f, "[bksp]"),
        }
    }
}

#[derive(Clone)]
struct ButtonList(Vec<Button>);

impl Debug for ButtonList {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = self.apply(0);

        write!(f, "{}: ", value)?;

        for button in &self.0 {
            write!(f, "{:?}", button)?;
        }

        Ok(())
    }
}

impl TryFrom<&str> for ButtonList {
    type Error = ();

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let buttons = value.split_whitespace()
            .map(|btn| btn.parse())
            .collect::<Result<Vec<Button>, ()>>()?;

        Ok(ButtonList(buttons))
    }
}

impl ButtonList {
    pub fn apply(&self, initial: i32) -> i32 {
        let mut current = initial;

        for button in &self.0 {
            let next = button.apply(current);

            // Limit
            if next <= 9999 {
                current = next;
            }
        }

        current
    }

    pub fn permutations(&self, n: usize) -> impl Iterator<Item=ButtonList> {
        (0..=n).flat_map(move |len| {
            repeat_n(self.0.iter(), len)
                .multi_cartesian_product()
                .map(|items| items.into_iter().cloned().collect())
                .map(|items| ButtonList(items))
        })
    }
}

struct RecursiveSolver {
    buttons: ButtonList,
    max_depth: usize,
    solutions: HashMap<i32, ButtonList>,
    search_path: Vec<Button>
}

impl RecursiveSolver {
    pub fn solve(buttons: ButtonList, max_depth: usize) -> Self {
        let mut solver = Self {
            buttons,
            max_depth,
            solutions: HashMap::new(),
            search_path: Vec::new()
        };

        solver.recursive_solve(0);

        solver
    }

    fn recursive_solve(&mut self, partial: i32) {
        if self.solutions.contains_key(&partial) {
            return;
        }

        // Add partial if never seen before
        let solution = ButtonList(self.search_path.clone());
        trace!(?solution);
        self.solutions.insert(
            partial,
            solution
        );

        // Exit condition
        if self.search_path.len() >= self.max_depth {
            return;
        }

        for i in 0..self.buttons.0.len() {
            let button = &self.buttons.0[i];

            self.search_path.push(*button);

            let result = button.apply(partial);
            let next_partial = if result <= 9999 {
                result
            } else {
                partial
            };

            self.recursive_solve(next_partial);

            self.search_path.pop();
        }
    }

    pub fn solution_sum(&self) -> usize {
        self.solutions.keys()
            .map(|val| *val as usize)
            .sum()
    }
}


fn part_one(buttons: ButtonList) -> usize {
    let unique_buttons: Vec<_> = buttons.permutations(3)
        .unique_by(|subset| subset.apply(0))
        .sorted_by_key(|subset| subset.apply(0))
        .collect();

    for subset in &unique_buttons {
        trace!(?subset)
    }

    unique_buttons
        .into_iter()
        .map(|subset| subset.apply(0) as usize)
        .sum()
}

fn recursive_part_one(buttons: ButtonList) -> usize {
    let solver = RecursiveSolver::solve(buttons, 3);
    solver.solution_sum()
}

fn part_two(buttons: ButtonList) -> usize {
    let solver = RecursiveSolver::solve(buttons, usize::MAX);
    solver.solution_sum()
}

fn main() {
    let problem_one = Problem::new("Day 05 - Part One")
        .named_example("Example", "[9] [*9] [/2] [1->9] [oct] [bksp]", 4268)
        .named_input("Input", include_str!("input"))
        .solution(part_one)
        .solution(recursive_part_one);

    let problem_two = Problem::new("Day 05 - Part Two")
        .named_example("Example", "[9] [*9] [/2] [1->9] [oct] [bksp]", 35332647)
        .named_input("Input", include_str!("input"))
        .solution(part_two);

    problem_one.solve();
    problem_two.solve();
}

#[cfg(test)]
mod test {
    use crate::{Button, ButtonList};

    #[test]
    fn test_button_replace() {
        let result = Button::Replace(1, 9).apply(101);

        assert_eq!(result, 909)
    }

    #[test]
    fn test_failed_case() {
        let sequence = ButtonList(vec![
            Button::Append(9),
            Button::Multiply(9),
            Button::Replace(1, 9)
        ]);

        let result = sequence.apply(0);

        assert_eq!(result, 89)
    }
}