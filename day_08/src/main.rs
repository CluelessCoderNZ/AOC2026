use std::fmt::Display;
use std::ops::Range;
use nu_ansi_term::Color;
use tracing::{info, trace};
use whakatatare::Problem;

#[derive(Debug, Clone)]
struct Input {
    seed: String,
    password: Range<usize>
}

impl Input {
    fn new(seed: &str, pass_start: usize, pass_length: usize) -> Self {
        Self {
            seed: seed.to_string(),
            password: pass_start..(pass_start + pass_length),
        }
    }
}

impl Display for Input {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.seed)
    }
}

fn step_seed(seed: String, n: usize) -> String {

    let range = (n-1)..(n-1+n);

    let mut chars = seed.chars().collect::<Vec<char>>();

    for i in range.rev() {
        chars.push(chars[i])
    }

    String::from_iter(chars)
}

fn get_min_step_n(seed: &String, i: usize) -> usize {
    let len = seed.len();

    if i < len {
        return 0;
    }

    let delta_i = i - len;
    let n = ((8.0*delta_i as f64 + 1.0).sqrt() - 1.0) / 2.0;

    n.floor() as usize + 1
}

fn get_location(seed: &String, i: usize) -> (usize, usize) {
    if i < seed.len() {
        return (0, i);
    }

    let delta_i = i - seed.len();

    let n = get_min_step_n(seed, i);
    let n_0 = (n * (n - 1)) / 2;
    let n_i = delta_i - n_0;

    (n, n_i)
}

fn get_previous_location(seed: &String, i: usize) -> Option<usize> {
    if i < seed.len() {
        return None;
    }

    let delta_i = i - seed.len();

    let n = get_min_step_n(seed, i);
    let n_0 = (n * (n - 1)) / 2;
    let n_i = delta_i - n_0;

    let prev_i =  2 * (n-1) - n_i;

    Some(prev_i)
}

fn get_initial_location(seed: &String, i: usize) -> usize {
    let mut current = i;

    while let Some(next) = get_previous_location(seed, current) {
        current = next;
    };

    current
}

fn log_locations(seed: &String, buffer: &String) {
    const N_COLOURS: [Color; 7] = [
        Color::Red,
        Color::Yellow,
        Color::Green,
        Color::Cyan,
        Color::Blue,
        Color::Purple,
        Color::Magenta
    ];

    let chars: Vec<_> = buffer.chars().collect();

    for (i, chr) in chars.iter().enumerate() {
        let (n, n_i) =  get_location(&seed, i);
        let colour = N_COLOURS[n % N_COLOURS.len()];

        let location_str = format!(
            "{}: {}-{}",
            colour.paint(String::from(*chr)),
            colour.paint(n.to_string()),
            n_i
        );

        let prev_location_str = match get_previous_location(&seed, i) {
            Some(prev_i) => {
                let (prev_n, prev_n_i) = get_location(&seed, prev_i);
                let prev_chr = chars[prev_i];
                let prev_colour = N_COLOURS[prev_n % N_COLOURS.len()];

                format!(
                    "{} -> ({}: {}-{})",
                    location_str,
                    prev_colour.paint(String::from(prev_chr)),
                    prev_colour.paint(prev_n.to_string()),
                    prev_n_i,
                )
            }
            None => {
                location_str.clone()
            }
        };

        let init_i = get_initial_location(&seed, i);
        let init_char = chars[init_i];

        let init_location_str = format!(
            "{} -> [{}: {}]",
            prev_location_str,
            init_char,
            init_i
        );

        let location = init_location_str;
        trace!(%location);
    }
}

fn naive_solver(input: Input) -> String {
    let mut buffer = input.seed.clone();
    let mut n = 1;

    while buffer.len() < input.password.end {
        buffer = step_seed(buffer, n);
        trace!(buffer);
        n += 1;
    }

    log_locations(&input.seed, &buffer);

    buffer.chars().skip(input.password.start-1).take(input.password.len()).collect::<String>()
}

fn fast_solver(input: Input) -> String {
    let mut password = String::with_capacity(input.password.len());

    for i in input.password {
        let init_i = get_initial_location(&input.seed, i-1);
        let chr = input.seed.chars().nth(init_i).unwrap();
        password.push(chr);
    }

    password
}



fn main() {
    let problem_one = Problem::new("Day 08 - Part One")
        .example(Input::new("abcde", 60, 8), String::from("dceacbed"))
        .input(Input::new("krtmwjgn", 1268, 16))
        .solution(naive_solver)
        .solution(fast_solver);

    let problem_two = Problem::new("Day 08 - Part Two")
        .example(Input::new("abcde", 100000000000060, 8), String::from("edebcaac"))
        .input(Input::new("krtmwjgn", 100000000001268, 16))
        .solution(fast_solver);

    problem_one.interactive();
    problem_two.solve();
}
