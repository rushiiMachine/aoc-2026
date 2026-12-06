use arrayvec::ArrayVec;
use std::collections::hash_map::Entry;
use std::collections::{HashMap, HashSet, VecDeque};

advent_of_code::solution!(6);

// Parses the input into a directed adjacency list + the maximum lightbulb id.
fn parse_adj_list(input: &str) -> HashMap<usize, ArrayVec<usize, 4>> {
    let mut adj = HashMap::<usize, ArrayVec<usize, 4>>::new();

    for line in input.lines() {
        let mut tokens = line.split(&['-', ',']);
        let start = tokens.next().unwrap()
            .parse::<usize>().unwrap();

        let ends = tokens
            .map(|tok| tok.parse::<usize>().unwrap())
            .collect::<ArrayVec<usize, 4>>();

        // Add reverse edges since graph is undirected
        for &end in &ends {
            adj.entry(end)
                .and_modify(|edges| edges.push(start))
                .or_insert_with(|| ArrayVec::from_iter([start]));
        }

        match adj.entry(start) {
            Entry::Occupied(mut edges) =>
                { edges.get_mut().extend(ends); }
            Entry::Vacant(edges) =>
                { edges.insert(ends); },
        }
    }
    adj
}


pub fn part_one(input: &str) -> Option<u64> {
    let adj = parse_adj_list(input);

    // Corner vertices only have 2 edges; find their ids
    let corners = adj.iter()
        .filter(|(_, neighbors)| neighbors.len() == 2)
        .map(|(&id, _)| id)
        .collect::<ArrayVec<_, 4>>();

    // Modified BFS to run from all 4 corners at once to find center
    let mut queue = VecDeque::from_iter(corners.iter().copied());
    let mut visited = HashSet::<usize>::from_iter(corners);
    while let Some(id) = queue.pop_front() {
        // Last node visited should be the center
        if queue.is_empty() {
            return Some(id as u64);
        }

        for &neighbor in &adj[&id] {
            // Check neighbor not already visited
            if visited.insert(neighbor) {
                queue.push_back(neighbor);
            }
        }
    }

    None
}

pub fn part_two(_input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(6));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
