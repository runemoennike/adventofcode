use itertools::Itertools;

pub fn part_1(input: &str) -> u32 {
    let operations = parse(input);
    let results = dfs_depth_limit(&operations, 3);
    results.iter().unique().sum()
}

pub fn part_2(input: &str) -> u32 {
    let operations = parse(input);
    let results = dfs_digit_limit(&operations);
    results.iter().unique().sum()
}

fn dfs_digit_limit(operations: &[Operation]) -> Vec<u32> {
    fn dfs(value: u32, operations: &[Operation], seen: &mut [bool; 10000]) {
        for &operation in operations.iter().filter(|&&op| can_execute(op, value)) {
            let new_value = execute(operation, value);
            if !seen[new_value as usize] {
                seen[new_value as usize] = true;
                dfs(new_value, operations, seen)
            }
        }
    }

    let mut seen = [false; 10_000];
    dfs(0, operations, &mut seen);
    (0..10000u32).filter(|&v| seen[v as usize]).collect()
}

fn dfs_depth_limit(operations: &[Operation], max_depth: i8) -> Vec<u32> {
    fn dfs(value: u32, operations: &[Operation], max_depth: i8) -> Vec<u32> {
        if max_depth == 0 {
            vec![value]
        } else {
            operations
                .iter()
                .flat_map(|&op| dfs(execute(op, value), operations, max_depth - 1))
                .collect()
        }
    }

    dfs(0, operations, max_depth)
}

fn can_execute(operation: Operation, value: u32) -> bool {
    match operation {
        Operation::Append(_) => value < 1000,
        Operation::Multiply(n) => value * n < 10000,
        Operation::Divide(n) => value > 1 && n > 1,
        Operation::Replace(a, b) => a != b && value.to_string().contains(&a.to_string()),
        Operation::Octal => value < 4096,
        Operation::Backspace => value > 0,
    }
}

fn execute(operation: Operation, value: u32) -> u32 {
    match operation {
        Operation::Append(n) => {
            if value == 0 {
                n
            } else {
                format!("{value}{n}").parse().unwrap()
            }
        }
        Operation::Multiply(n) => value * n,
        Operation::Divide(n) => value / n,
        Operation::Replace(a, b) => value
            .to_string()
            .replace(&a.to_string(), &b.to_string())
            .parse()
            .unwrap(),
        Operation::Octal => format!("{value:o}").parse().unwrap(),
        Operation::Backspace => value / 10,
    }
}

fn parse(input: &str) -> Vec<Operation> {
    input
        .trim()
        .split(' ')
        .map(|s| {
            if s == "[bksp]" {
                Operation::Backspace
            } else if s == "[oct]" {
                Operation::Octal
            } else if s.starts_with("[*") {
                let val = s[2..s.len() - 1].parse::<u32>().unwrap();
                Operation::Multiply(val)
            } else if s.starts_with("[/") {
                let val = s[2..s.len() - 1].parse::<u32>().unwrap();
                Operation::Divide(val)
            } else if s.contains("->") {
                let (a, b) = &s[1..s.len() - 1].split_once("->").unwrap();
                Operation::Replace(a.parse().unwrap(), b.parse().unwrap())
            } else {
                let val = s[1..s.len() - 1].parse::<u32>().unwrap();
                Operation::Append(val)
            }
        })
        .collect()
}

#[derive(Debug, PartialEq, Clone, Copy)]
enum Operation {
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Replace(u32, u32),
    Octal,
    Backspace,
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    const INPUT: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[rstest]
    #[case(0, Operation::Append(3), 3)]
    #[case(3, Operation::Append(3), 33)]
    #[case(0, Operation::Multiply(11), 0)]
    #[case(123, Operation::Multiply(11), 1353)]
    #[case(118, Operation::Divide(7), 16)]
    #[case(16, Operation::Divide(7), 2)]
    #[case(101, Operation::Replace(1, 8), 808)]
    #[case(0, Operation::Replace(0, 8), 8)]
    #[case(123, Operation::Octal, 173)]
    #[case(173, Operation::Octal, 255)]
    #[case(26, Operation::Backspace, 2)]
    #[case(2, Operation::Backspace, 0)]
    fn test_execute(#[case] value: u32, #[case] operation: Operation, #[case] result: u32) {
        assert_eq!(result, execute(operation, value));
    }

    #[test]
    fn test_parse() {
        let result = parse(INPUT);
        let expected = vec![
            Operation::Append(9),
            Operation::Multiply(9),
            Operation::Divide(2),
            Operation::Replace(1, 9),
            Operation::Octal,
            Operation::Backspace,
        ];
        assert_eq!(expected, result);
    }

    #[test]
    fn test_part_1() {
        let result = part_1(INPUT);
        assert_eq!(4268, result);
    }

    #[test]
    fn test_part_2() {
        let result = part_2(INPUT);
        assert_eq!(35332647, result);
    }
}
