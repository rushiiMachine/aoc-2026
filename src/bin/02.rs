use std::collections::HashMap;
use std::collections::hash_map::Entry;

advent_of_code::solution!(2);

const WAYPOINT_COUNT: i32 = 6;

/// Maps waypoints to their index within the repeating sequence of waypoints.
fn waypoint_to_idx(wp: char) -> i32 {
    match wp {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("invalid waypoint"),
    }
}

//         6 5 4 3 2 1
//         0 1 2 3 4 5
//
//         r o y g b v
// 6 0   r 6 1 2 3 4 5
// 5 1   o 5 6 1 2 3 4
// 4 2   y 4 5 6 1 2 3   // prev -> current waypoint distance transition matrix
// 3 3   g 3 4 5 6 1 2
// 2 4   b 2 3 4 5 6 1
// 1 5   v 1 2 3 4 5 6

/// Calculate the distance between two waypoints specified by their indices.
fn waypoints_dist(a_idx: i32, b_idx: i32) -> i32 {
    if a_idx >= b_idx {
        let prev_next_dist = WAYPOINT_COUNT - a_idx;
        prev_next_dist + b_idx
    } else {
        let curr_next_dist = WAYPOINT_COUNT - b_idx;
        let prev_next_dist = WAYPOINT_COUNT - a_idx;
        prev_next_dist - curr_next_dist
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let input = input.lines().next().unwrap();

    let mut total: i32 = 0;
    let mut prev: char = 'r';
    for curr in input.chars() {
        let prev_idx = waypoint_to_idx(prev);
        let curr_idx = waypoint_to_idx(curr);

        prev = curr;
        total += waypoints_dist(prev_idx, curr_idx);
    }

    Some(total as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    let input = input.lines().next().unwrap();

    // Maps a waypoint index to its frequency in the input
    let mut waypoint_counts: HashMap<i32, i32> =
        input.chars().fold(HashMap::new(), |mut counts, wp| {
            *counts.entry(waypoint_to_idx(wp)).or_insert(0) += 1;
            counts
        });

    let mut total = 0;
    let mut prev_idx = waypoint_to_idx('r');
    while !waypoint_counts.is_empty() {
        // Loop over each possible waypoint to find next distant candidate
        for i in 0..WAYPOINT_COUNT {
            let next_idx = (prev_idx - i).rem_euclid(WAYPOINT_COUNT);

            // Attempt to remove 1 from next waypoint counts
            match waypoint_counts.entry(next_idx) {
                Entry::Vacant(_) => continue,
                Entry::Occupied(mut cnt) => {
                    if *cnt.get() == 1 {
                        cnt.remove();
                    } else {
                        cnt.insert(*cnt.get() - 1);
                    }
                }
            }

            total += waypoints_dist(prev_idx, next_idx);
            prev_idx = next_idx;
            break;
        }
    }

    Some(total as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        assert_eq!(part_one("obbvb"), Some(16));
        assert_eq!(part_one("roygbv"), Some(11));
        assert_eq!(part_one("vbgyor"), Some(30));
        assert_eq!(part_one("vvvvvv"), Some(35));
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two("rybryb"), Some(32));
        assert_eq!(part_two("vrvbvg"), Some(33));
        assert_eq!(part_two("groovyyoyo"), Some(55));
        assert_eq!(part_two("roygbvroygbvroygbv"), Some(103));
    }
}
