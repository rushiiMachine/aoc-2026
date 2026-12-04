use itertools::Itertools;
use std::collections::HashSet;

advent_of_code::solution!(3);

#[derive(Debug, Ord, PartialOrd, Eq, PartialEq, Copy, Clone, Hash)]
struct Pair {
    x: i32,
    y: i32,
}

pub fn part_one(input: &str) -> Option<u64> {
    let grid = input
        .lines()
        .map(|line| line.chars().collect_vec())
        .collect_vec();

    let mut square_count = 0;
    for (l, line_top) in grid.iter().enumerate() {
        for (i, ic) in line_top.iter().enumerate() {
            if *ic != '#' {
                continue;
            }

            for (j, jc) in line_top.iter().enumerate().skip(i + 1) {
                if *jc != '#' {
                    continue;
                }

                let dist = j - i;

                // Verify matching bottom line also has corner pieces
                if let Some(line_bottom) = grid.get(l + dist)
                    && line_bottom[i] == '#'
                    && line_bottom[j] == '#'
                {
                    square_count += 1;
                }
            }
        }
    }

    Some(square_count)
}

pub fn part_two(input: &str) -> Option<u64> {
    let trees: Vec<Pair> = input
        .lines()
        .enumerate()
        .flat_map(|(y, line)| {
            line.char_indices()
                .filter(|(_x, c)| *c == '#')
                .map(move |(x, _c)| Pair {
                    x: x as i32,
                    y: y as i32,
                })
        })
        .collect();
    let trees_fast: HashSet<Pair> = trees.iter().copied().collect();

    let mut square_count = 0;
    for [&a, &b] in trees.iter().array_combinations() {
        // Avoid double-counting squares
        if a.x >= b.x {
            continue;
        }

        let x_delta = b.x - a.x;
        let y_delta = b.y - a.y;

        // Rotate vector 90deg to get left corner
        let c = Pair {
            x: a.x - y_delta,
            y: a.y + x_delta,
        };
        // Get opposite corner from left corner
        let d = Pair {
            x: c.x + x_delta,
            y: c.y + y_delta,
        };

        if trees_fast.contains(&c) && trees_fast.contains(&d) {
            square_count += 1;
        }
    }

    Some(square_count)
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    #[test]
    fn test_part_one() {
        assert_eq!(
            part_one(indoc! {"\
                #...#
                .....
                .....
                .....
                #...#
            "}),
            Some(1)
        );
        assert_eq!(
            part_one(indoc! {"\
                .#..#
                .....
                .....
                .#..#
                .....
            "}),
            Some(1)
        );
        assert_eq!(
            part_one(indoc! {"\
                .....
                .....
                .##..
                .##..
                .....
            "}),
            Some(1)
        );
        assert_eq!(
            part_one(indoc! {"\
                #.###
                .##.#
                ##.##
                .#.#.
                .##.#
            "}),
            Some(1)
        );

        assert_eq!(
            part_one(indoc! {"\
                #..#
                .##.
                .##.
                #..#
            "}),
            Some(2)
        );
        assert_eq!(
            part_one(indoc! {"\
                #...#
                .....
                ..#.#
                .....
                #.#.#
            "}),
            Some(2)
        );
        assert_eq!(
            part_one(indoc! {"\
                #...#..
                .......
                ..#...#
                .......
                #...#..
                .......
                ..#...#
            "}),
            Some(2)
        );
        assert_eq!(
            part_one(indoc! {"\
                .##..
                .##.#
                .....
                #.##.
                ..##.
            "}),
            Some(2)
        );

        assert_eq!(
            part_one(indoc! {"\
                #.#.#
                .....
                #.#.#
                .....
                #.#.#
            "}),
            Some(5)
        );

        assert_eq!(
            part_one(indoc! {"\
                #####
                #####
                #####
                #####
                #####
            "}),
            Some(30)
        );
    }

    #[test]
    fn test_part_two() {
        assert_eq!(
            part_two(indoc! {"\
                #...#
                .....
                .....
                .....
                #...#
            "}),
            Some(1)
        );
        assert_eq!(
            part_two(indoc! {"\
                .#...
                ....#
                .....
                #....
                ...#.
            "}),
            Some(1)
        );
        assert_eq!(
            part_two(indoc! {"\
                ..#..
                .....
                #...#
                .....
                ..#..
            "}),
            Some(1)
        );
        assert_eq!(
            part_two(indoc! {"\
                ....#..
                .......
                #......
                .......
                ......#
                .......
                ..#....
            "}),
            Some(1)
        );

        assert_eq!(
            part_two(indoc! {"\
                #..#..#
                .......
                .......
                #..#..#
                .......
                .......
                #..#..#
            "}),
            Some(6)
        );
        assert_eq!(
            part_two(indoc! {"\
                ..#....
                ....#..
                .#....#
                ...#...
                #....#.
                ..#....
                ....#..
            "}),
            Some(6)
        );

        assert_eq!(
            part_two(indoc! {"\
                #.###
                .##.#
                ##.##
                .#.#.
                .##.#
            "}),
            Some(5)
        );

        assert_eq!(
            part_two(indoc! {"\
                #.###
                .##.#
                ##.##
                .#.#.
                .##.#
            "}),
            Some(5)
        );

        assert_eq!(
            part_two(indoc! {"\
                #######
                #######
                #######
                #######
                #######
                #######
                #######
            "}),
            Some(196)
        );
    }
}
