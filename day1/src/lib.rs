use std::iter::{self, once};

use iter_accumulate::IterAccumulate; // Provides accumulate
use itertools::Itertools; // Provides tuple_windows

pub fn part1(input: &str) -> usize
{
    input.to_string()
        .lines()
        .map(|line| {
            let mut characters = line.chars();
            let letter = characters.next().expect("Line should not be empty");
            let numbers: String = characters.collect();

            let multiplier: i64 = match letter {
                'L' => -1,
                'R' => 1,
                _ => panic!("Invalid character {}", letter)
            };

            let number: i64 = numbers.parse().unwrap_or_else(|_| panic!("Failed to parse: {}", &numbers));
            number * multiplier
        })
        .accumulate(50, |init, next| init + next )
        .filter( |n| n % 100 == 0 )
        .count()
}

pub fn part2(input: &str) -> i64
{
    let deltas: Vec<_> = input.to_string()
        .lines()
        .map(|line| {
            let mut characters = line.chars();
            let letter = characters.next().expect("Line should not be empty");
            let numbers: String = characters.collect();

            let multiplier: i64 = match letter {
                'L' => -1,
                'R' => 1,
                _ => panic!("Invalid character {}", letter)
            };

            let number: i64 = numbers.parse().unwrap_or_else(|_| panic!("Failed to parse: {}", &numbers));
            number * multiplier
        })
        //.inspect(|d| println!("Delta {d}"))
        .collect();

    once(50).chain(deltas.into_iter())
        .accumulate(0, |init, next| init + next )
        //.inspect(|v| println!("Value {v}"))
        .tuple_windows()
        .fold(0, |prev, (n1, n2)| {
            // Put the first number in range [0,99]
            // Offset the second number by the same amount
            let wrapped_n1 = n1.rem_euclid(100);     // modulo operation (ie: -20 mod 100 = 80)
            let wrapped_n2 = n2 - (n1 - wrapped_n1); // n1 - wrapped_n1 is a multiple of 100

            // Now, the case for 0 is a bit funny, and needs to be calculated separately
            // Here's how to calculate, delta, how many the dial went of over the 0 position
            // If N1 = 0, and
            //   N2 = ]-Inf, -100] --> D = -N2/100
            //   N2 = [-99, 99]    --> D = 0       Note that the dial did not got over zero
            //   N2 = [100, +Inf[  --> D = N2/100
            // Otherwise, if N1 = [1, 99], and
            //   N2 = [-Inf, 0]    --> D = 1 + (-N2)/100
            //   N2 = [1, 99]      --> D = 0       Note that the dial did not go over zero
            //   N2 = [100, +Inf]  --> D = N2/100
            let delta = match wrapped_n1 {
                0 => match wrapped_n2 {
                    ..=-100   => -wrapped_n2 / 100,
                    -99..=99  => 0,
                    100..     => wrapped_n2 / 100
                },
                1..=99 => match wrapped_n2 {
                    ..=0   => 1 -wrapped_n2 / 100,
                    1..=99 => 0,
                    100..  => wrapped_n2 / 100
                }
                _ => panic!("This should never happen")
            };

            //println!("Going from {wrapped_n1} ({n1}) to {wrapped_n2} ({n2}), adding {delta} (total {})", prev+delta);
            prev + delta
        })
}