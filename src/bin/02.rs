advent_of_code::solution!(2);

const PATTERN : &str = "roygbv";


pub fn find_dist(pos: char, dest: char) -> u64 {
    let pos_idx = PATTERN.find(pos).unwrap();
    let dest_idx = PATTERN.find(dest).unwrap();
    let dist =(PATTERN.len() + dest_idx - pos_idx)%PATTERN.len();

    let dist = if dist == 0 { PATTERN.len() } else { dist };

    dist.try_into().unwrap()
}

pub fn part_one(input: &str) -> Option<u64> {

    let mut pos = 'r';
    let mut dist = 0;
    for c in input.trim().chars() {
        dist += find_dist(pos, c);
        pos = c;
    }

    Some(dist)
}

pub fn part_two(input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_find_dist(){
        let result = find_dist('r', 'o');
        assert_eq!(result, 1);
        let result = find_dist('o', 'b');
        assert_eq!(result, 3);
        let result = find_dist('b', 'b');
        assert_eq!(result, 6);
        let result = find_dist('b', 'v');
        assert_eq!(result, 1);
        let result = find_dist('v', 'b');
        assert_eq!(result, 5);
    }

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file_part("examples", DAY,1));
        assert_eq!(result, Some(11));
        let result = part_one(&advent_of_code::template::read_file_part("examples", DAY,2));
        assert_eq!(result, Some(30));
        let result = part_one(&advent_of_code::template::read_file_part("examples", DAY,3));
        assert_eq!(result, Some(35));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file_part("examples", DAY,1));
        assert_eq!(result, None);
    }
}
