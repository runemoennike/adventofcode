pub fn part_1(input: &str) -> usize {
    let map_rows = parse(input);

    println!("{:?}", map_rows);

    let mut count = 0;

    for (i, row) in map_rows.iter().enumerate() {
        for j in row {
            count += count_squares_southeast_from(i, *j, &map_rows);
        }
    }

    count
}

fn count_squares_southeast_from(i: usize, j: usize, map_rows: &[Vec<usize>]) -> usize {
    let mut num = 0;
    for (ii, row) in map_rows.iter().enumerate().skip(i + 1) {
        for jj in row {
            if *jj > j
                && (ii - i) == (*jj - j)
                && exists(i, *jj, map_rows)
                && exists(ii, j, map_rows)
            {
                // println!("found rect ({i},{j}), ({i},{jj}), ({ii},{jj}), ({ii}, {j})");
                num += 1;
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

    const MAP_1_A: &str = r"
#...#
.....
.....
.....
#...#
";

    const MAP_1_B: &str = r"
.#..#
.....
.....
.#..#
.....
";

    const MAP_1_C: &str = r"
.....
.....
.##..
.##..
.....
";

    const MAP_1_D: &str = r"
#.###
.##.#
##.##
.#.#.
.##.#
";

    const MAP_2_A: &str = r"
#..#
.##.
.##.
#..#
";
    const MAP_2_B: &str = r"
#...#
.....
..#.#
.....
#.#.#
";

    const MAP_2_C: &str = r"
#...#..
.......
..#...#
.......
#...#..
.......
..#...#
";

    const MAP_2_D: &str = r"
.##..
.##.#
.....
#.##.
..##.
";

    const MAP_5_A: &str = r"
#.#.#
.....
#.#.#
.....
#.#.#
";

    const MAP_30_A: &str = r"
#####
#####
#####
#####
#####
";

    #[rstest]
    #[case(MAP_1_A, 1)]
    #[case(MAP_1_B, 1)]
    #[case(MAP_1_C, 1)]
    #[case(MAP_1_D, 1)]
    #[case(MAP_2_A, 2)]
    #[case(MAP_2_B, 2)]
    #[case(MAP_2_C, 2)]
    #[case(MAP_2_D, 2)]
    #[case(MAP_5_A, 5)]
    #[case(MAP_30_A, 30)]
    fn test_part_1(#[case] input: &str, #[case] expected: usize) {
        let result = part_1(input);
        assert_eq!(result, expected);
    }
}
