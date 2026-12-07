use itertools::Itertools;
use std::collections::HashMap;

pub fn part_1(input: &str) -> i64 {
    let histogram = build_histogram(input);
    let top = histogram.iter().k_largest_by_key(3, |t| t.1);

    top.map(|t| t.0).product()
}

pub fn part_2(input: &str) -> i64 {
    let histogram = build_histogram(input);
    let bottom = histogram.iter().k_smallest_by_key(3, |t| t.1);

    bottom.map(|t| t.0).product()
}

fn build_histogram(input: &str) -> HashMap<i64, usize> {
    let lines = input.lines().filter(|s| !s.trim().is_empty());
    let numbers = lines.map(|l| {
        l.parse::<i64>()
            .expect("Input contained a non-integer entry: {err}.")
    });

    let mut histogram: HashMap<i64, usize> = HashMap::new();
    for number in numbers {
        histogram.entry(number).and_modify(|c| *c += 1).or_insert(1);
    }
    histogram
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = r"
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
        ";

    #[test]
    fn test_part_1() {
        let result = part_1(INPUT);
        assert_eq!(result, 186276);
    }

    #[test]
    fn test_part_2() {
        let result = part_2(INPUT);
        assert_eq!(result, 193050);
    }
}
