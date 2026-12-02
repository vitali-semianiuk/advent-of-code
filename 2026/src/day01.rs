use std::{collections::HashMap, fmt::Display};

pub fn solve(input: &str) -> (Box<dyn Display>, Box<dyn Display>) {
    (
        Box::new(solve_first_part(input)),
        Box::new(solve_second_part(input)),
    )
}

fn solve_first_part(input: &str) -> i32 {
    count(input).into_iter().rev().take(3).product()
}

fn solve_second_part(input: &str) -> i32 {
    count(input).into_iter().take(3).product()
}

fn count(input: &str) -> Vec<i32> {
    let counts = input.lines().map(|id| id.parse::<i32>().unwrap()).fold(
        HashMap::<i32, i32>::new(),
        |mut counts, id| {
            *counts.entry(id).or_default() += 1;
            counts
        },
    );

    let mut top = counts.into_iter().collect::<Vec<_>>();
    top.sort_by_key(|item| item.1);

    top.into_iter().map(|item| item.0).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";

    #[test]
    fn test_first_part() {
        let answer = 186276;

        assert_eq!(answer, solve_first_part(INPUT))
    }

    #[test]
    fn test_second_part() {
        let answer = 193050;

        assert_eq!(answer, solve_second_part(INPUT))
    }

    check_answers!(114404778, 301848182);
}
