advent_of_code::solution!(1);
use std::{cmp::Reverse, collections::BTreeMap};

pub fn str_to_list(input: &str) -> Vec<u64> {
    input
        .trim()
        .lines()
        .map(|x| x.parse::<u64>().unwrap())
        .collect()
}

pub fn top3_common(input: &[u64]) -> Vec<u64> {
    let mut occurrences: BTreeMap<u64, usize> = BTreeMap::new();
    for x in input {
        *occurrences.entry(*x).or_insert(0) += 1;
    }
    let mut o: Vec<(u64, usize)> = occurrences.into_iter().collect();
    o.sort_by_key(|(_, v)| Reverse(*v));
    o.into_iter().take(3).map(|(k, _)| k).collect()
}

pub fn least3_common(input: &[u64]) -> Vec<u64> {
    let mut occurrences: BTreeMap<u64, usize> = BTreeMap::new();
    for x in input {
        *occurrences.entry(*x).or_insert(0) += 1;
    }
    let mut o: Vec<(u64, usize)> = occurrences.into_iter().collect();
    o.sort_by_key(|(_, v)| *v);
    o.into_iter().take(3).map(|(k, _)| k).collect()
}

pub fn collapse(input: &[u64]) -> u64 {
    let mut result = 1;
    for k in input {
        result *= *k;
    }
    result
}

pub fn part_one(input: &str) -> Option<u64> {
    Some(collapse(&top3_common(&str_to_list(input))))
}

pub fn part_two(input: &str) -> Option<u64> {
    Some(collapse(&least3_common(&str_to_list(input))))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_input() {
        let result = str_to_list("12\n42\n26\n72\n");
        assert_eq!(result, vec![12, 42, 26, 72]);
    }

    #[test]
    fn test_top3_common() {
        let result = top3_common(&vec![1, 2, 3, 4, 5, 1, 1, 1, 12, 7, 8, 5, 42, 5, 12, 12]);
        assert_eq!(result, vec![1, 5, 12]);
    }

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
