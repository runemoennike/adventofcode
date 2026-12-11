pub fn part_1(input: &str) -> usize {
    let map_rows = parse(input);
    let mut count = 0;

    for (i, row) in map_rows.iter().enumerate() {
        for &j in row {
            count += count_aa_squares_southeast_from(i, j, &map_rows);
        }
    }

    count
}

pub fn part_2(input: &str) -> usize {
    let map_rows = parse(input);
    let mut count = 0;

    for (i, row) in map_rows.iter().enumerate() {
        for &j in row {
            count += count_any_squares_southeast_from(i, j, &map_rows);
        }
    }

    count
}

fn count_aa_squares_southeast_from(i: usize, j: usize, map_rows: &[Vec<usize>]) -> usize {
    let mut num = 0;
    for (ii, row) in map_rows.iter().enumerate().skip(i + 1) {
        for &jj in row {
            if jj > j && (ii - i) == (jj - j) && exists(i, jj, map_rows) && exists(ii, j, map_rows)
            {
                // println!("found rect ({i},{j}), ({i},{jj}), ({ii},{jj}), ({ii}, {j})");
                num += 1;
            }
        }
    }
    num
}

fn count_any_squares_southeast_from(i: usize, j: usize, map_rows: &[Vec<usize>]) -> usize {
    let mut num = 0;
    for (ii, row) in map_rows.iter().enumerate().skip(i) {
        for &jj in row {
            if jj > j {
                let di = ii - i;
                let dj = jj - j;

                if j >= di
                    && jj > j
                    && exists(ii + dj, jj - di, map_rows)
                    && exists(i + dj, j - di, map_rows)
                {
                    // println!("found rect ({i},{j}), ({i},{jj}), ({ii},{jj}), ({ii}, {j})");
                    num += 1;
                }
            }
        }
    }
    num
}

fn exists(i: usize, j: usize, map_rows: &[Vec<usize>]) -> bool {
    i < map_rows.len() && map_rows[i].contains(&j)
}

fn parse(input: &str) -> Vec<Vec<usize>> {
    input
        .trim()
        .lines()
        .map(|l| {
            l.trim()
                .chars()
                .enumerate()
                .filter_map(|(idx, c)| if c == '#' { Some(idx) } else { None })
                .collect()
        })
        .collect()
}

// pub fn part_2(input: &str) -> i32 {
// }

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    const MAP1_1_A: &str = r"
    #...#
    .....
    .....
    .....
    #...#
    ";

    const MAP1_1_B: &str = r"
    .#..#
    .....
    .....
    .#..#
    .....
    ";

    const MAP1_1_C: &str = r"
    .....
    .....
    .##..
    .##..
    .....
    ";

    const MAP1_1_D: &str = r"
    #.###
    .##.#
    ##.##
    .#.#.
    .##.#
    ";

    const MAP1_2_A: &str = r"
    #..#
    .##.
    .##.
    #..#
    ";
    const MAP1_2_B: &str = r"
    #...#
    .....
    ..#.#
    .....
    #.#.#
    ";

    const MAP1_2_C: &str = r"
    #...#..
    .......
    ..#...#
    .......
    #...#..
    .......
    ..#...#
    ";

    const MAP1_2_D: &str = r"
    .##..
    .##.#
    .....
    #.##.
    ..##.
    ";

    const MAP1_5_A: &str = r"
    #.#.#
    .....
    #.#.#
    .....
    #.#.#
    ";

    const MAP1_30_A: &str = r"
    #####
    #####
    #####
    #####
    #####
    ";

    #[rstest]
    #[case(MAP1_1_A, 1)]
    #[case(MAP1_1_B, 1)]
    #[case(MAP1_1_C, 1)]
    #[case(MAP1_1_D, 1)]
    #[case(MAP1_2_A, 2)]
    #[case(MAP1_2_B, 2)]
    #[case(MAP1_2_C, 2)]
    #[case(MAP1_2_D, 2)]
    #[case(MAP1_5_A, 5)]
    #[case(MAP1_30_A, 30)]
    fn test_part_1(#[case] input: &str, #[case] expected: usize) {
        let result = part_1(input);
        assert_eq!(result, expected);
    }

    const MAP2_1_A: &str = r"
    #...#
    .....
    .....
    .....
    #...#
    ";

    const MAP2_1_B: &str = r"
    .#...
    ....#
    .....
    #....
    ...#.
    ";

    const MAP2_1_C: &str = r"
    ..#..
    .....
    #...#
    .....
    ..#..
    ";

    const MAP2_1_D: &str = r"
    ....#..
    .......
    #......
    .......
    ......#
    .......
    ..#....
    ";

    const MAP2_6_A: &str = r"
    #..#..#
    .......
    .......
    #..#..#
    .......
    .......
    #..#..#
    ";

    const MAP2_6_B: &str = r"
    ..#....
    ....#..
    .#....#
    ...#...
    #....#.
    ..#....
    ....#..
    ";

    const MAP2_5_A: &str = r"
    #.###
    .##.#
    ##.##
    .#.#.
    .##.#
    ";

    const MAP2_196_A: &str = r"
    #######
    #######
    #######
    #######
    #######
    #######
    #######
    ";

    #[rstest]
    #[case(MAP2_1_A, 1)]
    #[case(MAP2_1_B, 1)]
    #[case(MAP2_1_C, 1)]
    #[case(MAP2_1_D, 1)]
    #[case(MAP2_6_A, 6)]
    #[case(MAP2_6_B, 6)]
    #[case(MAP2_5_A, 5)]
    #[case(MAP2_196_A, 196)]
    fn test_part_2(#[case] input: &str, #[case] expected: usize) {
        let result = part_2(input);
        assert_eq!(result, expected);
    }
}
