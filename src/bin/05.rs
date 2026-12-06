use itertools::{Itertools, repeat_n};
use std::collections::HashSet;

advent_of_code::solution!(5);

// Convert an integer in decimal representation to octal
// while still stored as a base-10 integer.
fn dec_to_oct(mut n: u64) -> u64 {
    let mut multiplier = 1u64;
    let mut rems = 0u64;
    while n > 0 {
        rems += (n % 8) * multiplier;
        multiplier *= 10;
        n /= 8;
    }
    rems
}

// Replace digits within a base-10 non-negative number
fn replace_digits(mut num: u64, old: u8, new: u8) -> u64 {
    assert!(old <= 9 && new <= 9);

    if num == 0 && old == 0 {
        return new as u64;
    }

    let mut res = 0;
    let mut multiplier = 1u64;
    while num > 0 {
        let digit = num % 10;
        if digit == old as u64 {
            res += (new as u64) * multiplier;
        } else {
            res += digit * multiplier;
        }
        multiplier *= 10;
        num /= 10;
    }
    res
}

#[derive(Debug, Ord, PartialOrd, Eq, PartialEq, Copy, Clone, Hash)]
enum Button {
    Append(u8),
    Multiply(u8),
    Divide(u8),
    Replace(u8, u8),
    Octal,
    Backspace,
}

fn parse_button(input: &str) -> Vec<Button> {
    let input = input.lines().next().unwrap();
    let mut buttons = Vec::new();

    for token in input.split(' ') {
        let button = match token.as_bytes() {
            b"[oct]" => Button::Octal,
            b"[bksp]" => Button::Backspace,
            [b'[', digit @ b'0'..=b'9', b']'] => Button::Append(*digit - b'0'),
            [b'[', b'*', digit @ b'0'..=b'9', b']'] => Button::Multiply(*digit - b'0'),
            [b'[', b'/', digit @ b'0'..=b'9', b']'] => Button::Divide(*digit - b'0'),
            [
                b'[',
                digit1 @ b'0'..=b'9',
                b'-',
                b'>',
                digit2 @ b'0'..=b'9',
                b']',
            ] => Button::Replace(*digit1 - b'0', *digit2 - b'0'),
            _ => panic!("unknown token: {token}"),
        };
        buttons.push(button);
    }
    buttons
}

#[inline]
fn emulate_buttons(start: u64, buttons: &[Button]) -> u64 {
    buttons.iter().fold(start, move |state, button| match button {
        Button::Append(digit) => state * 10 + (*digit as u64),
        Button::Multiply(digit) => state * (*digit as u64),
        Button::Divide(digit) => state / (*digit as u64),
        Button::Replace(old, new) => replace_digits(state, *old, *new),
        Button::Octal => dec_to_oct(state),
        Button::Backspace => state / 10,
    })
}

pub fn part_one(input: &str) -> Option<u64> {
    let buttons = parse_button(input);
    let orderings = repeat_n(buttons.into_iter(), 3)
        .multi_cartesian_product();

    Some(orderings
        .map(|btns| emulate_buttons(0, &*btns))
        .unique()
        .sum())
}

pub fn part_two(input: &str) -> Option<u64> {
    let buttons = parse_button(input);

    let mut visited = HashSet::new();
    let mut found = vec![0u64];

    while let Some(num) = found.pop() {
        // Don't re-process duplicates
        if !visited.insert(num) {
            continue;
        }

        for btn in buttons.iter().copied() {
            let new_num = emulate_buttons(num, &[btn]);
            if new_num > 9999 {
                continue;
            }

            if !visited.contains(&new_num) {
                found.push(new_num);
            }
        }
    }

    Some(visited.into_iter().sum())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_emulator() {
        assert_eq!(0, emulate_buttons(0, &[]));
        assert_eq!(1, emulate_buttons(0, &[
            Button::Append(9),
            Button::Octal,
            Button::Backspace,
        ]));
        assert_eq!(2, emulate_buttons(0, &[
            Button::Append(9),
            Button::Divide(2),
            Button::Divide(2),
        ]));
        assert_eq!(4, emulate_buttons(0, &[
            Button::Append(9),
            Button::Divide(2),
        ]));
        assert_eq!(5, emulate_buttons(0, &[
            Button::Append(9),
            Button::Octal,
            Button::Divide(2),
        ]));
        assert_eq!(8, emulate_buttons(0, &[
            Button::Append(9),
            Button::Multiply(9),
            Button::Backspace,
        ]));
        assert_eq!(9, emulate_buttons(0, &[
            Button::Append(9),
        ]));
        assert_eq!(11, emulate_buttons(0, &[
            Button::Append(9),
            Button::Octal,
        ]));
        assert_eq!(13, emulate_buttons(0, &[
            Button::Append(9),
            Button::Octal,
            Button::Octal,
        ]));
        assert_eq!(36, emulate_buttons(0, &[
            Button::Append(9),
            Button::Divide(2),
            Button::Multiply(9),
        ]));
        assert_eq!(40, emulate_buttons(0, &[
            Button::Append(9),
            Button::Multiply(9),
            Button::Divide(2),
        ]));
        assert_eq!(49, emulate_buttons(0, &[
            Button::Append(9),
            Button::Append(9),
            Button::Divide(2),
        ]));
        assert_eq!(81, emulate_buttons(0, &[
            Button::Append(9),
            Button::Multiply(9),
        ]));
        assert_eq!(89, emulate_buttons(0, &[
            Button::Append(9),
            Button::Multiply(9),
            Button::Replace(1, 9),
        ]));
        assert_eq!(99, emulate_buttons(0, &[
            Button::Append(9),
            Button::Append(9),
        ]));
        assert_eq!(119, emulate_buttons(0, &[
            Button::Append(9),
            Button::Octal, Button::Append(9),
        ]));
        assert_eq!(121, emulate_buttons(0, &[
            Button::Append(9),
            Button::Multiply(9),
            Button::Octal,
        ]));
        assert_eq!(143, emulate_buttons(0, &[
            Button::Append(9),
            Button::Append(9),
            Button::Octal,
        ]));
        assert_eq!(729, emulate_buttons(0, &[
            Button::Append(9),
            Button::Multiply(9),
            Button::Multiply(9),
        ]));
        assert_eq!(819, emulate_buttons(0, &[
            Button::Append(9),
            Button::Multiply(9),
            Button::Append(9),
        ]));
        assert_eq!(891, emulate_buttons(0, &[
            Button::Append(9),
            Button::Append(9),
            Button::Multiply(9),
        ]));
        assert_eq!(999, emulate_buttons(0, &[
            Button::Append(9),
            Button::Append(9),
            Button::Append(9),
        ]));
    }

    #[test]
    fn test_octal_conversion() {
        assert_eq!(dec_to_oct(125), 175);
        assert_eq!(dec_to_oct(900), 1604);
    }

    #[test]
    fn test_digits_replace() {
        assert_eq!(replace_digits(0, 1, 0), 0);
        assert_eq!(replace_digits(1, 1, 0), 0);
        assert_eq!(replace_digits(1234, 1, 0), 234);
        assert_eq!(replace_digits(12340, 2, 9), 19340);
    }

    #[test]
    fn test_part_one() {
        assert_eq!(part_one("[9] [*9] [/2] [1->9] [oct] [bksp]"), Some(4268));
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two("[9] [*9] [/2] [1->9] [oct] [bksp]"), Some(35332647));
    }
}
