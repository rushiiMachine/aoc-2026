use arrayvec::ArrayVec;
use bitvec::prelude::*;
use std::collections::{HashMap, VecDeque};

advent_of_code::solution!(6);

// Parses the input into a directed adjacency list + the maximum lightbulb id.
fn parse_adj_list(input: &str) -> (HashMap<usize, ArrayVec<usize, 4>>, usize) {
    let mut adj = HashMap::new();
    let mut max_id = None;

    for line in input.lines() {
        let mut nodes = line.split(&['-', ',']);

        let start = nodes.next().unwrap()
            .parse::<usize>().unwrap();
        let edges = adj.entry(start)
            .or_insert_with(|| ArrayVec::new());

        while let Some(end) = nodes.next() {
            let end = end.parse::<usize>().unwrap();
            edges.push(end);

            max_id = max_id.max(Some(end));
        }

        max_id = max_id.max(Some(start));
    }

    (adj, max_id.unwrap())
}

// Convert directed adjacency list into flat undirected adjacency matrix;
// with each edge mapped into the matrix as `start * length + end`.
// `length` is the maximum light bulb id seen in the graph.
fn convert_adj_mat(adj: &HashMap<usize, ArrayVec<usize, 4>>, length: usize) -> BitVec {
    let mut adj_mat = BitVec::repeat(false, length * length);

    for (&start, edges) in adj {
        for &end in edges {
            adj_mat.set((start - 1) * length + (end - 1), true);
            adj_mat.set((end - 1) * length + (start - 1), true);
        }
    }
    adj_mat
}

pub fn part_one(input: &str) -> Option<u64> {
    let (adj, count) = parse_adj_list(input);
    let adj_mat = convert_adj_mat(&adj, count);

    // Corner vertices only have 2 edges; find their ids
    let mut corners = ArrayVec::<usize, 4>::new();
    for start in 1..=count {
        let mut edges = 0;
        for end in 1..=count {
            if adj_mat[(start - 1) * count + (end - 1)] {
                edges += 1;
            }
        }
        if edges == 2 {
            corners.push(start);
        }
    }

    // Modified BFS to run from all 4 corners at once to find center
    let mut queue = VecDeque::from_iter(corners.iter().copied());
    let mut visited: BitVec<usize> = BitVec::repeat(false, count);
    for &node in &corners {
        visited.set(node - 1, true);
    }
    while let Some(id) = queue.pop_front() {
        // Last node visited should be the center
        if queue.is_empty() {
            return Some(id as u64);
        }

        for neighbor in 1..=count {
            // Ensure edge exists
            if !adj_mat[(id - 1) * count + (neighbor - 1)] {
                continue;
            }

            // Check neighbor not already visited
            if !visited.replace(neighbor - 1, true) {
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
