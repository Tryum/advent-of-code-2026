advent_of_code::solution!(4);

fn match_char(l: &mut char, r: &char) -> bool {
    if l == r || r == &'?' {
        true
    } else if l == &'?' {
        *l = *r;
        true
    } else {
        false
    }
}

fn match_pattern(pattern: &str, line: &str) -> bool {
    let mut pattern_b: Vec<char> = pattern.chars().collect();
    let mut i = 0;
    for c in line.chars() {
        let pc = &mut pattern_b[i];
        if !match_char(pc, &c) {
            return false;
        }
        i = (i + 1) % pattern_b.len();
    }
    true
}

fn solve_line(input: &str) -> u64 {
    for i in 0..input.len() {
        if match_pattern(&input[0..=i], input) {
            return (i + 1) as u64;
        }
    }
    0
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut result = 0;
    for l in input.trim().lines() {
        result += solve_line(l);
    }
    Some(result)
}

pub fn part_two(input: &str) -> Option<u64> {
    let barcode: String = input.trim().lines().collect();
    let result = solve_line(&barcode);
    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_match_pattern() {
        assert!(match_pattern("rgb", "rgbr"));
        assert!(!match_pattern("r", "rgbr"));
        assert!(match_pattern("r", "???"));
    }

    #[test]
    fn test_solve_line() {
        let input = &advent_of_code::template::read_file("examples", DAY);

        let line = input.lines().nth(0).unwrap();
        assert_eq!(solve_line(line), 3);
        let line = input.lines().nth(1).unwrap();
        assert_eq!(solve_line(line), 2);
        let line = input.lines().nth(2).unwrap();
        assert_eq!(solve_line(line), 5);
        let line = input.lines().nth(3).unwrap();
        assert_eq!(solve_line(line), 4);
        let line = input.lines().nth(4).unwrap();
        assert_eq!(solve_line(line), 1);
        let line = input.lines().nth(5).unwrap();
        assert_eq!(solve_line(line), 1);
    }

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(result, Some(16));
    }
}
