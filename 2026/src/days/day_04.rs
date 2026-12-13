use std::collections::VecDeque;

use itertools::Itertools;

const ANY: i8 = 0;

pub fn part_1(input: &str) -> usize {
    let barcodes = parse_many(input);

    let mut sum = 0;
    for barcode in barcodes {
        let Some(instructions) = bfs_shortest(&barcode) else {
            panic!("Did not find solution for {barcode:?}");
        };
        println!("Found {instructions:?} for {barcode:?}.");

        sum += instructions.len();
    }

    sum
}

pub fn part_2(input: &str) -> usize {
    let barcode = parse_many(input).concat();

    for len in 1..barcode.len() {
        let segments: Vec<&[i8]> = barcode.chunks(len).collect();
        if segments_are_equal(len, &segments) {
            return len;
        }
    }

    barcode.len()
}

fn segments_are_equal(tested_length: usize, segments: &[&[i8]]) -> bool {
    if segments.len() < 2 {
        return true;
    }

    for idx in 0..tested_length {
        if !segments
            .iter()
            .map(|s| if idx < s.len() { s[idx] } else { 0 })
            .filter(|&n| n > 0)
            .all_equal()
        {
            return false;
        }
    }

    true
}

fn bfs_shortest(barcode: &[i8]) -> Option<Vec<i8>> {
    let alphabet: Vec<i8> = barcode
        .iter()
        .copied()
        .filter(|&n| n != ANY)
        .unique()
        .collect();

    if alphabet.is_empty() {
        return Some(vec![1]);
    }

    let mut queue = VecDeque::from_iter(alphabet.iter().copied().map(|n| vec![n]));

    while let Some(instructions) = queue.pop_front() {
        if instructions.len() > barcode.len() {
            panic!("Instructions are now longer than barcode.");
        }
        if can_produce(&instructions, barcode) {
            return Some(instructions);
        }
        queue.extend(
            alphabet
                .iter()
                .copied()
                .map(|n| [instructions.as_slice(), &[n]].concat()),
        );
    }

    return None;
}

fn can_produce(instructions: &[i8], barcode: &[i8]) -> bool {
    let instructions_len = instructions.len();
    for idx in 0..barcode.len() {
        if barcode[idx] != 0 && instructions[idx % instructions_len] != barcode[idx] {
            return false;
        }
    }
    true
}

fn parse_many(input: &str) -> Vec<Vec<i8>> {
    input.trim().lines().map(parse_one).collect()
}

fn parse_one(input: &str) -> Vec<i8> {
    input
        .trim()
        .chars()
        .map(|c| match c {
            '?' => ANY,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            'r' => 6,
            c => panic!("Unexpected char {c}"),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[test]
    fn test_part_1() {
        const INPUT: &str = r"
        rgbrgbrgbr
        ?rv
        o??v???y
        ??bg?v??
        ??b?????
        ???????
        ";

        assert_eq!(16, part_1(INPUT));
    }

    #[test]
    fn test_part_2() {
        const INPUT: &str = r"
        rro??
        ?g
        ?g???
        ??r?????
        ??g?
        ??
        yy?v?o
        ???v
        b?g??
        ?y??v?or
        ????r?o
        ??
        ?????
        ?r??v?r
        ";

        assert_eq!(16, part_2(INPUT));
    }

    #[rstest]
    #[case("rgb", "rgbrgbrgbr")]
    #[case("vr", "?rv")]
    #[case("ovyvo", "o??v???y")]
    #[case("bvbg", "??bg?v??")]
    #[case("b", "??b?????")]
    #[case("r", "???????")]
    fn test_matcher(#[case] instructions: &str, #[case] barcode: &str) {
        assert!(can_produce(&parse_one(instructions), &parse_one(barcode)));
    }

    #[rstest]
    #[case("rgb", "rrbrgbrgbr")]
    #[case("v", "?rv")]
    #[case("oyvo", "o??v???y")]
    #[case("bvbg", "?obg?v??")]
    #[case("b", "??b??o??")]
    #[case("r", "????rg??")]
    fn test_matcher_neg(#[case] instructions: &str, #[case] barcode: &str) {
        assert!(!can_produce(&parse_one(instructions), &parse_one(barcode)));
    }
}
