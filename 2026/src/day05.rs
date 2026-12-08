use std::{collections::HashSet, fmt::Display, str::FromStr};

#[derive(Debug)]
enum Button {
    Number(u32),
    Multiply(u32),
    Divide(u32),
    Replace(u32, u32),
    Octal,
    Backspace,
}

impl Button {
    fn apply(&self, input: u32) -> u32 {
        match self {
            Button::Number(digit) => input * 10 + digit,
            Button::Multiply(digit) => input * digit,
            Button::Divide(digit) => input / digit,
            Button::Replace(from, to) => input
                .to_string()
                .replace(&from.to_string(), &to.to_string())
                .parse()
                .expect("invalid value"),
            Button::Octal => format!("{input:o}").parse().expect("invalid value"),
            Button::Backspace => input / 10,
        }
    }
}

impl FromStr for Button {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let string = s
            .strip_prefix("[")
            .ok_or("unparsable button, expected '['")?
            .strip_suffix("]")
            .ok_or("unparsable button, expected ']'")?;

        let button = match string {
            "oct" => Self::Octal,
            "bksp" => Self::Backspace,
            s => {
                if let Some((from, to)) = s.split_once("->") {
                    Self::Replace(parse_digit(from)?, parse_digit(to)?)
                } else if let Some(digit) = s.strip_prefix("*") {
                    Self::Multiply(parse_digit(digit)?)
                } else if let Some(digit) = s.strip_prefix("/") {
                    Self::Divide(parse_digit(digit)?)
                } else {
                    Self::Number(parse_digit(s)?)
                }
            }
        };

        Ok(button)
    }
}

fn parse_digit(value: &str) -> Result<u32, String> {
    let digit = value.parse::<i32>().map_err(|_| "invalid digit")?;

    if !(0..=9).contains(&digit) {
        return Err("invalid digit".to_string());
    }

    Ok(digit as u32)
}

pub fn solve(input: &str) -> (Box<dyn Display>, Box<dyn Display>) {
    (
        Box::new(solve_first_part(input)),
        Box::new(solve_second_part(input)),
    )
}

fn solve_first_part(input: &str) -> u32 {
    sum_of_results(input, Some(3))
}

fn solve_second_part(input: &str) -> u32 {
    sum_of_results(input, None)
}

fn sum_of_results(input: &str, limit: Option<u8>) -> u32 {
    let buttons = input
        .split_whitespace()
        .map(|l| l.parse().expect("invalid input"))
        .collect::<Vec<Button>>();

    let mut results = HashSet::new();
    results.insert(0);

    find_all_results(&buttons, 0, &mut results, limit);

    results.iter().sum()
}

fn find_all_results(buttons: &[Button], state: u32, results: &mut HashSet<u32>, depth: Option<u8>) {
    if let Some(depth) = depth
        && depth == 0
    {
        return;
    }

    for button in buttons {
        let result = button.apply(state);
        if result > 9_999 {
            continue;
        }

        if results.insert(result) || depth.is_some() {
            find_all_results(buttons, result, results, depth.map(|d| d - 1))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]
";

    #[test]
    fn test_first_part() {
        let answer = 4268;

        assert_eq!(answer, solve_first_part(INPUT))
    }

    #[test]
    fn test_second_part() {
        let answer = 35332647;

        assert_eq!(answer, solve_second_part(INPUT))
    }

    check_answers!(19872, 38115539);
}
