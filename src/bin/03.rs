use std::collections::HashSet;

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
    let grid: Vec<&[u8]> = input.trim().lines().map(str::as_bytes).collect();

    let height = grid.len();
    let width = grid[0].len();

    let mut map = HashSet::new();

    for (y, row) in grid.iter().enumerate() {
        for (x, c) in row.iter().enumerate() {
            if c == &b'#' {
                //scan
                for y2 in y..height {
                    for x2 in x + 0..width {
                        if (y2 > y || x2 > x) && grid[y2][x2] == b'#' {
                            let dx = x2 as isize - x as isize;
                            let dy = y2 as isize - y as isize;

                            let x3 = x2.checked_sub_signed(dy);
                            let y3 = y2.checked_add_signed(dx);

                            if x3.is_some_and(|x| x < width) && y3.is_some_and(|y| y < height) {
                                let x3 = x3.unwrap();
                                let y3 = y3.unwrap();

                                if grid[y3][x3] == b'#' {
                                    let x4 = x3.checked_sub_signed(dx);
                                    let y4 = y3.checked_sub_signed(dy);
                                    if x4.is_some_and(|x| x < width)
                                        && y4.is_some_and(|y| y < height)
                                    {
                                        let x4 = x4.unwrap();
                                        let y4 = y4.unwrap();
                                        if grid[y4][x4] == b'#' {
                                            let mut coord =
                                                vec![(x, y), (x2, y2), (x3, y3), (x4, y4)];
                                            coord.sort();

                                            if !map.contains(&coord) {
                                                map.insert(coord);
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    Some(map.len() as u64)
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
        assert_eq!(result, Some(1));
        let result = part_two(&&advent_of_code::template::read_file_part(
            "examples", DAY, 5,
        ));
        assert_eq!(result, Some(1));
        let result = part_two(&&advent_of_code::template::read_file_part(
            "examples", DAY, 3,
        ));
        assert_eq!(result, Some(6));
        let result = part_two(&&advent_of_code::template::read_file_part(
            "examples", DAY, 6,
        ));
        assert_eq!(result, Some(6));
        let result = part_two(&&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(result, Some(5));
        let result = part_two(&&advent_of_code::template::read_file_part(
            "examples", DAY, 7,
        ));
        assert_eq!(result, Some(196));
    }
}
