use std::fmt::Display;

const NEIGHBORS: [(i32, i32); 8] = [
    (-1, -1),
    (-1, 0),
    (-1, 1),
    (0, -1),
    (0, 1),
    (1, -1),
    (1, 0),
    (1, 1),
];

pub fn solve(input: &str) -> (Box<dyn Display>, Box<dyn Display>) {
    (
        Box::new(solve_first_part(input)),
        Box::new(solve_second_part(input)),
    )
}

fn solve_first_part(input: &str) -> usize {
    let mut field = input
        .lines()
        .map(|line| line.chars().collect())
        .collect::<Vec<Vec<_>>>();

    remove_paper(&mut field)
}

fn solve_second_part(input: &str) -> usize {
    let mut field = input
        .lines()
        .map(|line| line.chars().collect())
        .collect::<Vec<Vec<_>>>();

    let mut result = 0;

    loop {
        let diff = remove_paper(&mut field);
        if diff == 0 {
            break;
        }

        result += diff;
    }

    result
}

fn remove_paper(field: &mut [Vec<char>]) -> usize {
    let height = field.len() as i32;
    let width = field[0].len() as i32;

    let mut to_remove = Vec::new();

    for x in 0..width {
        for y in 0..height {
            if field[y as usize][x as usize] != '@' {
                continue;
            }

            let mut count = 0;

            for (dx, dy) in NEIGHBORS {
                let nx = usize::try_from(x + dx).ok();
                let ny = usize::try_from(y + dy).ok();

                if let Some(nx) = nx
                    && let Some(ny) = ny
                    && let Some(cell) = field.get(ny).and_then(|r| r.get(nx))
                    && *cell == '@'
                {
                    count += 1;
                }
            }

            if count < 4 {
                to_remove.push((x, y));
            }
        }
    }

    for (x, y) in to_remove.iter() {
        field[*y as usize][*x as usize] = 'x';
    }

    to_remove.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = "..@@.@@@@.
@@@.@.@.@@
@@@@@.@.@@
@.@@@@..@.
@@.@@@@.@@
.@@@@@@@.@
.@.@.@.@@@
@.@@@.@@@@
.@@@@@@@@.
@.@.@@@.@.
";

    #[test]
    fn test_first_part() {
        let answer = 13;

        assert_eq!(answer, solve_first_part(INPUT))
    }

    #[test]
    fn test_second_part() {
        let answer = 43;

        assert_eq!(answer, solve_second_part(INPUT))
    }

    check_answers!(1356, 8713);
}
