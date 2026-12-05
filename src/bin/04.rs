use itertools::Itertools;

advent_of_code::solution!(4);

/// Figures out the minimum cost of a broken barcode.
fn barcode_cost(line: &str) -> usize {
    let codes = line.chars().collect_vec();

    let min_cost = codes.iter()
        .filter(|&c| *c != '?')
        .unique()
        .count()
        .max(1); // If all wildcards, bound cost to 1

    // Search for all possible costs until found
    'cost: for cost in min_cost..line.len() {
        // Copy start template to populate wildcards
        let mut repeating = Vec::from_iter(codes.iter().take(cost).copied());

        // Verify the rest of the barcode, populating the start when needed
        for i in cost..line.len() {
            // Index into template (repeating string)
            let i_repeating = i % cost;

            if codes[i] == '?' {
                // Ignore wildcard in barcode
                continue;
            } else if repeating[i_repeating] == '?' {
                // Populate wildcard in repeating template
                repeating[i_repeating] = codes[i];
            } else if codes[i] != repeating[i_repeating] {
                // Mismatch; code already fixed
                continue 'cost;
            }
        }

        return cost;
    }

    // No shorter cost found
    line.len()
}

pub fn part_one(input: &str) -> Option<u64> {
    Some(input.lines()
        .map(barcode_cost)
        .sum::<usize>() as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    let input = input.lines().join("");

    Some(barcode_cost(&*input) as u64)
}

#[cfg(test)]
mod tests {
    use indoc::indoc;
    use super::*;

    #[test]
    fn test_part_one() {
        assert_eq!(barcode_cost("rgbrgbrgbr"), 3);
        assert_eq!(barcode_cost("?rv"), 2);
        assert_eq!(barcode_cost("o??v???y"), 5);
        assert_eq!(barcode_cost("??bg?v??"), 4);
        assert_eq!(barcode_cost("??b?????"), 1);
        assert_eq!(barcode_cost("???"), 1);

        assert_eq!(barcode_cost("??ogo"), 2);
        assert_eq!(barcode_cost(""), 0);

        const INPUT: &str = indoc! {"\
            rgbrgbrgbr
            ?rv
            o??v???y
            ??bg?v??
            ??b?????
            ???
        "};

        assert_eq!(part_one(INPUT), Some(16));
    }

    #[test]
    fn test_part_two() {
        const INPUT: &str = indoc! {"\
            rro??
            ?g
            ?g???
            ??r?????
            ??g?
            ??
            yy?v?o
            ???v
            b?g??
            ?y??v?or
            ????r?o
            ??
            ?????
            ?r??v?r
        "};

        assert_eq!(part_two(INPUT), Some(16));
    }
}
