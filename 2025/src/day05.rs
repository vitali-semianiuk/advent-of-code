use std::fmt::Display;

pub fn solve(input: &str) -> (Box<dyn Display>, Box<dyn Display>) {
    (
        Box::new(solve_first_part(input)),
        Box::new(solve_second_part(input)),
    )
}

fn solve_first_part(input: &str) -> usize {
    let (ranges, ingridients) = input.split_once("\n\n").unwrap();

    let ranges = ranges.lines().map(|l| {
        let (start, end) = l.split_once('-').unwrap();
        let start = start.parse::<i64>().unwrap();
        let end = end.parse::<i64>().unwrap();
        (start, end)
    });

    ingridients
        .lines()
        .filter(|i| {
            let i = i.parse::<i64>().unwrap();
            ranges.clone().any(|(start, end)| i >= start && i <= end)
        })
        .count()
}

fn solve_second_part(_input: &str) -> i32 {
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = "3-5
10-14
16-20
12-18

1
5
8
11
17
32
";

    #[test]
    fn test_first_part() {
        let answer = 3;

        assert_eq!(answer, solve_first_part(INPUT))
    }

    #[ignore]
    #[test]
    fn test_second_part() {
        let answer = 42;

        assert_eq!(answer, solve_second_part(INPUT))
    }

    // check_answers!(567, 42);
}
