use std::fmt::{Debug, Formatter};
use std::str::FromStr;
use nu_ansi_term::Color;
use tracing::{info, trace};
use whakatatare::parser::{InputParser, SimpleLineInputParser};
use whakatatare::Problem;

#[derive(Copy, Clone, PartialEq, Eq)]
pub enum BarcodeColour {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet
}

impl TryFrom<char> for BarcodeColour {
    type Error = ();

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(BarcodeColour::Red),
            'o' => Ok(BarcodeColour::Orange),
            'y' => Ok(BarcodeColour::Yellow),
            'g' => Ok(BarcodeColour::Green),
            'b' => Ok(BarcodeColour::Blue),
            'v' => Ok(BarcodeColour::Violet),
            _ => Err(())
        }
    }
}

impl Debug for BarcodeColour {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let char = match self {
            BarcodeColour::Red => Color::LightRed.paint("r"),
            BarcodeColour::Orange => Color::Rgb(255, 165, 0).paint("o"),
            BarcodeColour::Yellow => Color::LightYellow.paint("y"),
            BarcodeColour::Green => Color::LightGreen.paint("g"),
            BarcodeColour::Blue => Color::LightBlue.paint("b"),
            BarcodeColour::Violet => Color::LightPurple.paint("v")
        };

        write!(f, "{}", char)
    }
}

#[derive(Clone)]
pub struct UnresolvedBarcode(pub Vec<Option<BarcodeColour>>);

impl FromStr for UnresolvedBarcode {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let codes = s.chars()
            .map(|c|
                match c {
                    '?' => Ok(None),
                    c => Ok(Some(BarcodeColour::try_from(c)?)),
                }
            )
            .collect::<Result<Vec<_>, ()>>()?;

        Ok(UnresolvedBarcode(codes))
    }
}

impl Debug for UnresolvedBarcode {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        for code in &self.0 {
            match code {
                Some(c) => write!(f, "{:?}", c)?,
                None => write!(f, "{}", Color::LightGray.paint("?"))?
            }
        }

        Ok(())
    }
}

#[derive(Debug, Clone)]
pub struct BarcodeList(pub Vec<UnresolvedBarcode>);

impl TryFrom<&str> for BarcodeList {
    type Error = ();

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let parser = SimpleLineInputParser::default();
        let barcodes = parser.parse_input(value).map_err(|_| ())?;

        Ok(BarcodeList(barcodes))
    }
}

impl BarcodeList {
    pub fn merge(self) -> UnresolvedBarcode {
        UnresolvedBarcode(
            self.0.into_iter()
                .flat_map(|barcode| barcode.0.into_iter())
                .collect()
        )
    }
}


fn find_min_cycle(barcode: UnresolvedBarcode) -> UnresolvedBarcode {
    'code_loop: for code_size in 1..barcode.0.len() {
        let mut valid_code = vec![];

        for i in 0..code_size {
            let result = barcode.0.iter()
                .skip(i)
                .step_by(code_size)
                .try_fold(None, |acc, code|
                    match (acc, code) {
                        (Some(a), Some(b)) => if a == b {
                            Ok(Some(a))
                        } else {
                            Err(())
                        },
                        (Some(a), None) => Ok(Some(a)),
                        (None, Some(b)) => Ok(Some(b)),
                        (None, None) => Ok(None),
                    }
                );

            if let Ok(code) = result {
                valid_code.push(code.cloned());
            } else {
                continue 'code_loop;
            }

        }

        return UnresolvedBarcode(valid_code);
    }

    return barcode;
}

fn part_one(input: BarcodeList) -> usize {
    input.0.into_iter()
        .map(|barcode| {
            let min_code = find_min_cycle(barcode.clone());
            let barcode_log = format!("{:?} = {:?}", barcode, min_code);
            trace!(%barcode_log);

            min_code.0.len()
        })
        .sum()
}

fn part_two(input: BarcodeList) -> usize {
    let barcode = input.merge();

    let min_code = find_min_cycle(barcode);
    let barcode_log = format!("{:?}", min_code);
    info!(%barcode_log);

    min_code.0.len()
}

fn main() {
    let problem_one = Problem::new("Day Three - Part One")
        .named_example("Example", include_str!("example"), 16)
        .named_input("Input", include_str!("input"))
        .solution(part_one);

    let problem_two = Problem::new("Day Three - Part Two")
        .named_example("Example", include_str!("example_2"), 16)
        .named_input("Input", include_str!("input"))
        .solution(part_two);

    problem_one.solve();
    problem_two.solve();
}
