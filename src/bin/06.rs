use arrayvec::ArrayVec;
use bitvec::vec::BitVec;
use std::collections::hash_map::Entry;
use std::collections::{HashMap, VecDeque};

advent_of_code::solution!(6);

type BulbId = usize;
type GraphAdjList = HashMap<BulbId, ArrayVec<BulbId, 4>>;

// Parses the undirected graph input into a directed adjacency list & maximum bulb id seen.
fn parse_adj_list(input: &str) -> GraphAdjList {
    let mut adj = GraphAdjList::new();

    for line in input.lines() {
        let mut tokens = line.split(&['-', ',']);
        let start = tokens.next().unwrap()
            .parse::<BulbId>().unwrap();

        let ends = tokens
            .map(|tok| tok.parse::<BulbId>().unwrap())
            .collect::<ArrayVec<BulbId, 4>>();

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

// Corner vertices only have 2 edges; find their ids
fn find_corners(adj: &GraphAdjList) -> ArrayVec<BulbId, 4> {
    adj.iter()
        .filter(|&(_, neighbors)| neighbors.len() == 2)
        .map(|(&id, _)| id)
        .collect::<ArrayVec<_, 4>>()
}

pub fn part_one(input: &str) -> Option<u64> {
    let adj = parse_adj_list(input);
    let max_id = *adj.keys().max().unwrap();
    let corners = find_corners(&adj);

    // Modified BFS to run from all 4 corners at once to find center
    let mut found = VecDeque::from_iter(corners.iter().copied());
    let mut visited = BitVec::<usize>::repeat(false, max_id);
    for &id in &corners {
        // Mark corners as visited first
        visited.set(id - 1, true);
    }
    while let Some(id) = found.pop_front() {
        // Last node visited should be the center
        if found.is_empty() {
            return Some(id as u64);
        }

        for &neighbor in &adj[&id] {
            // Ensure neighbor is not already visited
            if !visited.replace(neighbor - 1, true) {
                found.push_back(neighbor);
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
