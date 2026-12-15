use std::collections::{HashMap, HashSet, VecDeque};

use itertools::Itertools;

pub fn part_1(input: &str) -> u32 {
    let graph = parse(input);
    let corner_ids: Vec<u32> = graph
        .iter()
        .filter_map(|(id, conns)| if conns.len() == 2 { Some(*id) } else {None})
        .collect();

    println!("{} nodes.", graph.len());
    println!("Corners are IDs {:?}.", corner_ids);
    println!("Edges are IDs {:?}.", graph.iter().filter_map(|(id, conns)| if conns.len() == 3 {Some(*id)} else {None}).collect::<Vec<u32>>());

    let mut frontier: VecDeque<u32> = VecDeque::from(corner_ids);
    let mut escape_distances: HashMap<u32, u32> = HashMap::new();


    while !frontier.is_empty() {

        let id = frontier.pop_front().unwrap();
        let conns = &graph[&id];

        if escape_distances.contains_key(&id) {
            continue;
        }
        
        if conns.len() < 3 {
            escape_distances.insert(id, 0);
        } else {
            let nearest_escape_dist = 
                conns
                    .iter()
                    .filter_map(|cid| {
                        if escape_distances.contains_key(cid) {
                            Some(escape_distances[cid])
                        } else {
                            None
                        }
                    })
                    .min()
                    .expect("Node was not on the edge, but also had no connections with escape distance set.");
            escape_distances.insert(
                id,
                nearest_escape_dist + 1
            );
        }

        let unvisited_conns = conns.iter().filter(|cid| ! escape_distances.contains_key(cid));
        frontier.extend(unvisited_conns);
    }

    *escape_distances.iter().max_by_key(|(_, dist)| **dist).expect("No max.").0
}

fn parse(input: &str) -> HashMap<u32, HashSet<u32>> {
    let mut graph: HashMap<u32, HashSet<u32>> = HashMap::new();

    for line in input.trim().lines() {
        let split = line.trim().split_once('-').unwrap();
        let (id, conns): (u32, Vec<u32>) = (
            split.0.parse().unwrap(),
            split.1.split(',').map(|s| s.parse().unwrap()).collect(),
        );

        graph.entry(id).or_default().extend(&conns);
        for conn in conns {
            graph.entry(conn).or_default().insert(id);
        }
    }

    graph
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    static INPUT: &str = r"
    7-8
    6-9,8
    1-4,6
    5-7,6,2
    9-2,4
    3-1
    8-3
    ";

    #[test]
    fn test_parse() {
        let result = parse(INPUT);

        let expected = HashMap::from([
            (1, HashSet::from([3, 4, 6])),
            (2, HashSet::from([5, 9])),
            (3, HashSet::from([1, 8])),
            (4, HashSet::from([1, 9])),
            (5, HashSet::from([2, 6, 7])),
            (6, HashSet::from([1, 5, 8, 9])),
            (7, HashSet::from([5, 8])),
            (8, HashSet::from([3, 6, 7])),
            (9, HashSet::from([2, 4, 6])),
        ]);

        assert_eq!(result, expected);
    }

    #[test]
    fn test_part_1() {
        let result = part_1(INPUT);
        assert_eq!(6, result);
    }
}
