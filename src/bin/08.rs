advent_of_code::solution!(8);

#[derive(Debug, PartialEq, Eq)]
struct Input {
    seed: String,
    password_start: usize,
    password_length: usize,
}

fn parse_input(input: &str) -> Option<Input> {
    let mut lines = input.trim().lines();
    let seed = lines.next()?.strip_prefix("Seed: ")?;
    let start = lines
        .next()?
        .strip_prefix("Password start: ")?
        .parse()
        .ok()?;
    let length = lines
        .next()?
        .strip_prefix("Password length: ")?
        .parse()
        .ok()?;
    Some(Input {
        seed: seed.to_string(),
        password_start: start,
        password_length: length,
    })
}

fn get_step(seed_len: usize, pos: usize) -> usize {
    let discriminant = 1 + 8 * pos - 8 * seed_len;
    let step_exact = ((discriminant as f64).sqrt() - 1.0) / 2.0;
    step_exact.ceil() as usize
}

fn get_char(seed: &str, mut pos: usize) -> char {
    let seed_len = seed.len();
    while pos > seed_len {
        let block = get_step(seed_len, pos);
        let len_before_block = seed_len + (block - 1) * block / 2;
        let offset_in_block = pos - len_before_block;
        pos = 2 * block - offset_in_block;
    }
    seed.chars().nth(pos - 1).unwrap()
}

fn solve(input: &str, start_shift: usize) -> Option<String> {
    let mut input = parse_input(input)?;
    input.password_start += start_shift;

    let mut password = Vec::new();

    for pos in input.password_start..(input.password_start + input.password_length) {
        let c = get_char(&input.seed, pos);
        password.push(c);
    }
    Some(password.iter().collect())
}

pub fn part_one(input: &str) -> Option<String> {
    solve(input, 0)
}

const PART_TWO_SHIFT: usize = 100_000_000_000_000;
pub fn part_two(input: &str) -> Option<String> {
    solve(input, PART_TWO_SHIFT)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_input() {
        let result = parse_input(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(
            result,
            Some(Input {
                seed: "abcde".to_owned(),
                password_start: 60,
                password_length: 8
            })
        )
    }

    #[test]
    fn test_get_step() {
        assert_eq!(get_step(5, 06), 1);
        assert_eq!(get_step(5, 07), 2);
        assert_eq!(get_step(5, 08), 2);
        assert_eq!(get_step(5, 09), 3);
        assert_eq!(get_step(5, 10), 3);
        assert_eq!(get_step(5, 11), 3);
        assert_eq!(get_step(5, 12), 4);
        assert_eq!(get_step(5, 13), 4);
        assert_eq!(get_step(5, 14), 4);
        assert_eq!(get_step(5, 15), 4);
    }

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("dceacbed".to_owned()));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("edebcaac".to_owned()));
    }
}
