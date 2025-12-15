use std::collections::HashMap;

use counters::Countable;
use itertools::Itertools;
use regex::Regex;

pub fn part1(input: &str) -> usize
{
    //let re = Regex::new(r"\[(?<lights>[.#]+)\] (?<buttons>\(.+\)) \{(?<joltage>[\d,]+)\}").unwrap();
    let re_lights  = Regex::new(r"\[(?<lights>[.#]+)\]").unwrap();
    let re_buttons = Regex::new(r"\((?<buttons>.+?)\)").unwrap();
    let re_joltage = Regex::new(r"\{(?<joltage>[\d,]+)\}").unwrap();


    let light_target = re_lights.captures_iter(input)
        .map(|c| c["lights"]
            .chars()
            .map( |c| c == '#')
            .collect::<Vec<_>>()
        )
        .collect::<Vec<_>>();
    // println!("{light_target:?}");

    let buttons_list = input.lines()
        .map(|line| re_buttons.captures_iter(line)
            .map(|c| c["buttons"]
                .split(',')
                .map(|n| n.parse::<i32>().unwrap() )
                .collect::<Vec<_>>()
            ).collect::<Vec<_>>()
        )
        .collect::<Vec<_>>();
    // println!("{buttons_list:?}");

    // let joltage = re_joltage.captures_iter(input)
    //     .map(|c| c["joltage"]
    //         .split(",")
    //         .map(|n| n.parse::<i32>().unwrap() )
    //         .collect::<Vec<_>>()
    //     )
    //     .collect::<Vec<_>>();
    // println!("{joltage:?}");

    let mut n_pushed = 0;
    for (target, buttons) in light_target.into_iter().zip(buttons_list.into_iter()) {
        // Try each combination of buttons (pressed a single time)
        'outer: for combination_length in 1..buttons.len() {
            for button_subset in buttons.iter().combinations(combination_length) {

                // Calculate resulting state
                let result_counter: HashMap<i32, usize> = button_subset.iter()
                    .flat_map(|v| v.into_iter().map(|v| *v ) )
                    .count_items()
                    .collect();

                let result = (0..target.len())
                    .map(|idx| idx as i32 )
                    .map(|idx| (result_counter.get(&idx).unwrap_or(&0) % 2) == 1)
                    .collect::<Vec<_>>();

                if result == target {
                    n_pushed += button_subset.len();
                    break 'outer;
                }
            }
        }
    }

    n_pushed
}

// pub fn part2(input: &str) -> usize
// {
//     0
// }
