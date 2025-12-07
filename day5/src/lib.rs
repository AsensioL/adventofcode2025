use std::ops::RangeInclusive;

use itertools::Itertools;
use regex::Regex;


pub fn part1(input: &str) -> usize
{
    // Renges regex
    let ranges_re = Regex::new(r"(?<n1>\d+)-(?<n2>\d+)").unwrap();

    // Numbers regex
    // Use flag m (multiline) so ^ and $ match start/end of line
    // Use optional \s at the end of the line because of Windows's CRLF
    let numbers_re = Regex::new(r"(?m)^(\d+)\s*$").unwrap();

    let ranges = ranges_re.captures_iter(input)
        .map(|c| [&c["n1"], &c["n2"]].into_iter()
            .map( |sc| sc.parse::<u64>().unwrap() )
            .collect_tuple::<(u64, u64)>()
            .unwrap()
        )
        .map(|(n1,n2)| n1..=n2 )
        .collect::<Vec<_>>();
    // println!("{ranges:?}");

    let numbers  = numbers_re.captures_iter(input)
        .map( |c| c[1].parse::<u64>().unwrap() )
        .collect::<Vec<_>>();
    // println!("{numbers:?}");

    let numbers_in_ranges = numbers.into_iter()
        .filter(|n| ranges.iter().any( |r| r.contains(n) ))
        .collect::<Vec<_>>();
    // println!("numbers_in_ranges = {numbers_in_ranges:?}");

    numbers_in_ranges.len()
}

fn compact_ranges(mut input: Vec<RangeInclusive<u64>>) -> Vec<RangeInclusive<u64>> {
    if input.len() == 0 { return input; }

    // Sorting the input allows a bit of optimization
    input.sort_by_key(|r| (*r.start(),*r.end()) );

    let mut existing_ranges = vec![input[0].clone()];

    for i_range in input.into_iter() {
        let mut range_added = false;
        let i0 = *i_range.start();
        let ie = *i_range.end();

        for e_idx in 0..existing_ranges.len() {
            let existing_range = existing_ranges[e_idx].clone();
            let e0 = *existing_range.start();
            let ee = *existing_range.end();

            if i0 < e0 { panic!("This cannot happen, input is sorted"); }
            else if existing_range.contains(&i0) { // Start of incoming range is included, let's see...
                if existing_range.contains(&ie) { // end of incoming range is included (whole input range is included). Nothing to do.
                    range_added = true;
                    break;
                } else if ie > ee { // input range is larger then existing range. Expand existing range with new end.
                    existing_ranges[e_idx] = e0..=ie;
                    range_added = true;
                    break;
                }
            }
        }

        if !range_added {
            existing_ranges.push(i_range);
        }
    }

    existing_ranges
}

pub fn part2(input: &str) -> u64
{
    // Renges regex
    let ranges_re = Regex::new(r"(?<n1>\d+)-(?<n2>\d+)").unwrap();

    let ranges = ranges_re.captures_iter(input)
        .map(|c| [&c["n1"], &c["n2"]].into_iter()
            .map( |sc| sc.parse::<u64>().unwrap() )
            .collect_tuple::<(u64, u64)>()
            .unwrap()
        )
        .map(|(n1,n2)| n1..=n2 )
        .collect::<Vec<_>>();
    // println!("{ranges:?}");

    // Put each number into a set (non-duplication)... Well, this is very slow for large inputs
    //ranges.into_iter()
    //    .flat_map(|r| r.into_iter() )
    //    .unique()
    //    .count() as u64

    let compacted_ranges = compact_ranges(ranges);

    // println!("{compacted_ranges:?}");
    compacted_ranges.into_iter()
        .map(|r| r.count() as u64 )
        .sum()
}
