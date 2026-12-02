use itertools::Itertools;
use std::collections::HashMap;

advent_of_code::solution!(1);

fn parse_input(input: &str) -> Vec<u64> {
    // Parse lines of 3-digit ids into a map associating the id -> its frequency
    let id_counts: HashMap<u64, u64> =
        input
            .lines()
            .map(|l| l.parse::<u64>().unwrap())
            .fold(HashMap::new(), |mut counts, id| {
                counts.entry(id)
                    .and_modify(|v| *v += 1)
                    .or_insert(1);
                return counts;
            });

    id_counts
        .into_iter()
        .sorted_unstable_by_key(|(_, count)| *count)
        .map(|(id, _)| id)
        .collect::<Vec<u64>>()
}

pub fn part_one(input: &str) -> Option<u64> {
    Some(parse_input(input).iter()
                           .rev()
                           .take(3)
                           .product::<u64>())
}

pub fn part_two(input: &str) -> Option<u64> {
    Some(parse_input(input).iter()
                           .take(3)
                           .product::<u64>())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
