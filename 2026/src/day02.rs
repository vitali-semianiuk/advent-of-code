use std::{cmp::Reverse, fmt::Display};

pub fn solve(input: &str) -> (Box<dyn Display>, Box<dyn Display>) {
    (
        Box::new(solve_first_part(input)),
        Box::new(solve_second_part(input)),
    )
}

fn solve_first_part(input: &str) -> i32 {
    calculate_distance(input.trim().chars().map(color_to_index).collect())
}

fn solve_second_part(input: &str) -> i32 {
    let mut colors = input.trim().chars().map(color_to_index).collect::<Vec<_>>();
    colors.sort_by_key(|&color| (color != 0, Reverse(color)));

    calculate_distance(colors)
}

fn calculate_distance(colors: Vec<i32>) -> i32 {
    let mut distance = 0;
    let mut position = 0;

    colors.into_iter().for_each(|index| {
        if index > position {
            distance += index - position
        } else {
            distance += index + 6 - position;
        }

        position = index;
    });

    distance
}

fn color_to_index(color: char) -> i32 {
    match color {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("unexpected color"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_first_part() {
        assert_eq!(16, solve_first_part("obbvb"));
        assert_eq!(11, solve_first_part("roygbv"));
        assert_eq!(30, solve_first_part("vbgyor"));
        assert_eq!(35, solve_first_part("vvvvvv"));
    }

    #[test]
    fn test_second_part() {
        assert_eq!(32, solve_second_part("rybryb"));
        assert_eq!(33, solve_second_part("vrvbvg"));
        assert_eq!(55, solve_second_part("groovyyoyo"));
        assert_eq!(103, solve_second_part("roygbvroygbvroygbv"));
    }

    check_answers!(3585, 5977);
}
