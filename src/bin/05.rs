use std::collections::HashSet;

advent_of_code::solution!(5);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Button {
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Replace(char, char),
    Octal,
    Backspace,
    Null,
}

fn parse_button(input: &str) -> Button {
    match input.as_bytes() {
        b"[oct]" => Button::Octal,
        [b'[', a, b'-', b'>', b, b']'] => Button::Replace(*a as char, *b as char),
        [b'[', b'*', a, b']'] => Button::Multiply((a - b'0') as u64),
        [b'[', b'/', a, b']'] => Button::Divide((a - b'0') as u64),
        [b'[', a, b']'] => Button::Append((a - b'0') as u64),
        b"[bksp]" => Button::Backspace,
        _ => Button::Null,
    }
}

fn apply_instr(screen: u64, button: Button) -> u64 {
    match button {
        Button::Append(n) => screen * 10 + n,
        Button::Multiply(n) => screen * n,
        Button::Divide(n) => screen / n,
        Button::Replace(a, b) => screen
            .to_string()
            .replace(a, &b.to_string())
            .parse::<u64>()
            .unwrap(),
        Button::Octal => format!("{screen:o}").parse::<u64>().unwrap(),
        Button::Backspace => screen / 10,
        Button::Null => unreachable!(),
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let instructions: Vec<Button> = input.split_ascii_whitespace().map(parse_button).collect();
    let mut result_set = HashSet::new();
    for a in &instructions {
        let stage1_screen = apply_instr(0, *a);
        for b in &instructions {
            let stage2_screen = apply_instr(stage1_screen, *b);

            for c in &instructions {
                let stage3_screen = apply_instr(stage2_screen, *c);
                result_set.insert(stage3_screen);
            }
        }
    }
    Some(result_set.into_iter().sum())
}

pub fn part_two(input: &str) -> Option<u64> {
    let instructions: Vec<Button> = input.split_ascii_whitespace().map(parse_button).collect();
    let mut result_set = HashSet::new();

    let mut stack = Vec::new();
    stack.push(0);

    while let Some(screen) = stack.pop() {
        for i in &instructions {
            let result = apply_instr(screen, *i);
            if result > 9999 {
                continue;
            }

            if result_set.insert(result) {
                stack.push(result);
            }
        }
    }

    Some(result_set.into_iter().sum())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_apply_instr() {
        assert_eq!(apply_instr(0, Button::Append(3)), 3);
        assert_eq!(apply_instr(3, Button::Append(3)), 33);
        assert_eq!(apply_instr(0, Button::Multiply(11)), 0);
        assert_eq!(apply_instr(123, Button::Multiply(11)), 1353);
        assert_eq!(apply_instr(118, Button::Divide(7)), 16);
        assert_eq!(apply_instr(16, Button::Divide(7)), 2);
        assert_eq!(apply_instr(101, Button::Replace('1', '8')), 808);
        assert_eq!(apply_instr(0, Button::Replace('0', '8')), 8);
        assert_eq!(apply_instr(123, Button::Octal), 173);
        assert_eq!(apply_instr(173, Button::Octal), 255);
        assert_eq!(apply_instr(26, Button::Backspace), 2);
        assert_eq!(apply_instr(2, Button::Backspace), 0);
    }

    #[test]
    fn test_parse_button() {
        assert_eq!(parse_button("[oct]"), Button::Octal);
        assert_eq!(parse_button("[1->9]"), Button::Replace('1', '9'));
        assert_eq!(parse_button("[*5]"), Button::Multiply(5));
        assert_eq!(parse_button("[/3]"), Button::Divide(3));
        assert_eq!(parse_button("[6]"), Button::Append(6));
        assert_eq!(parse_button("[bksp]"), Button::Backspace);
    }

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(4268));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(35332647));
    }
}
