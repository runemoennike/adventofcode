use itertools::Itertools;

const NUM_SYMBOLS: i32 = 6;

pub fn part_1(input: &str) -> i32 {
    let jumps = parse(input);

    run(jumps)
}

pub fn part_2(input: &str) -> i32 {
    let jumps = parse(input).sorted_by(|a, b| b.cmp(a));

    run(jumps)
}

fn run(jumps: impl Iterator<Item = i32>) -> i32 {
    let mut sum = 0;
    for (from, to) in std::iter::once(0).chain(jumps).tuple_windows() {
        sum += (to - from - 1).rem_euclid(NUM_SYMBOLS) + 1;
    }

    sum
}

fn parse(input: &str) -> impl Iterator<Item = i32> {
    input.trim().chars().map(|c| match c {
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        'r' => 6,
        c => panic!("Unexpected char {c}"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("obbvb", 16)]
    #[case("roygbv", 11)]
    #[case("vbgyor", 30)]
    #[case("vvvvvv", 35)]
    fn test_part_1(#[case] input: &str, #[case] expected: i32) {
        let result = part_1(input);
        assert_eq!(result, expected);
    }

    #[rstest]
    #[case("rybryb", 32)]
    #[case("vrvbvg", 33)]
    #[case("groovyyoyo", 55)]
    #[case("roygbvroygbvroygbv", 103)]
    fn test_part_2(#[case] input: &str, #[case] expected: i32) {
        let result = part_2(input);
        assert_eq!(result, expected);
    }
}
