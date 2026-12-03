advent_of_code::solution!(3);

pub fn part_one(input: &str) -> Option<u64> {
    let grid: Vec<&[u8]> = input.trim().lines().map(str::as_bytes).collect();

    let height = grid.len();
    let width = grid[0].len();

    let mut count = 0;

    for (y, row) in grid.iter().enumerate() {
        for (x, c) in row.iter().enumerate() {
            if c == &b'#' {
                //scan
                for x2 in x + 1..width {
                    if grid[y][x2] == b'#' {
                        let side = x2 - x;
                        let y2 = y + side;
                        if y2 < height && grid[y2][x] == b'#' && grid[y2][x2] == b'#' {
                            count += 1;
                        }
                    }
                }
            }
        }
    }

    Some(count)
}

pub fn part_two(input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&&advent_of_code::template::read_file_part(
            "examples", DAY, 1,
        ));
        assert_eq!(result, Some(1));
        let result = part_one(&&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(result, Some(1));
        let result = part_one(&&advent_of_code::template::read_file_part(
            "examples", DAY, 3,
        ));
        assert_eq!(result, Some(5));
        let result = part_one(&&advent_of_code::template::read_file_part(
            "examples", DAY, 4,
        ));
        assert_eq!(result, Some(30));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&&advent_of_code::template::read_file_part(
            "examples", DAY, 1,
        ));
        assert_eq!(result, None);
    }
}
