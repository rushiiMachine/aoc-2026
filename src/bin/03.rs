use itertools::Itertools;

advent_of_code::solution!(3);

pub fn part_one(input: &str) -> Option<u64> {
    let grid = input.lines()
        .map(|line| line.chars().collect_vec())
        .collect_vec();

    let mut square_count = 0;
    for (l, line_top) in grid.iter().enumerate() {
        for (i, ic) in line_top.iter().enumerate() {
            if *ic != '#' { continue; }

            for (j, jc) in line_top.iter().enumerate().skip(i + 1) {
                if *jc != '#' { continue; }

                let dist = j - i;

                // Verify matching bottom line also has corner pieces
                if (l + dist) >= grid.len() { continue; }
                let line_bottom = &*grid[l + dist];

                if line_bottom[i] != '#' { continue; }
                if line_bottom[j] != '#' { continue; }

                square_count += 1;
            }
        }
    }

    Some(square_count)
}

pub fn part_two(input: &str) -> Option<u64> {
    None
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
        assert_eq!(part_two(""), None);
    }
}
