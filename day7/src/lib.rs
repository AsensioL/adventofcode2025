use std::collections::HashMap;

use itertools::Itertools;
use rectangle::{Rectangle, Rectangular, RectangularData};

pub fn part1(input: &str) -> usize
{
    let data = Rectangle::from_char_str(input).unwrap();

    let start = data.iter_coord_and_data()
        .find(|(_, &c)| c == 'S')
        .map(|(pos, _)| pos)
        .unwrap();

    let splitter_positions = data.iter_coord_and_data()
        .filter(|(_, &c)| c == '^')
        .map(|(pos, _)| pos)
        .collect::<Vec<_>>();

    let mut splits = 0;
    let mut beams = vec![start]; // Track position of all the beams (debugging)
    let mut beams_previous_row = vec![start]; // Informs next iteration
    for row in 1..data.get_height() {
        let splitters_this_row = splitter_positions.iter()
            .map(|c| c.to_owned())
            .filter(|(beam_row, _)| *beam_row == row)
            .collect::<Vec<_>>();

        let beams_next_row = beams_previous_row.into_iter()
            .flat_map(|old_beam_pos| {
                let new_beam_pos = (old_beam_pos.0 +1, old_beam_pos.1);
                if splitters_this_row.contains(&new_beam_pos) {
                    splits += 1;
                    let beam_left =  (new_beam_pos.0, new_beam_pos.1 - 1);
                    let beam_right = (new_beam_pos.0, new_beam_pos.1 + 1);
                    vec![beam_left, beam_right]
                } else {
                    vec![new_beam_pos]
                }
            })
            .unique()
            .collect::<Vec<(usize, usize)>>();

        beams.extend(&beams_next_row);

        beams_previous_row = beams_next_row;
    }

    // println!("{}", data.to_string_with_changes(|pos, c| {
    //     if beams.contains(&pos) {
    //         '|'
    //     } else {
    //         c
    //     }
    // }));

    splits
}

/// Combine an array of (key, count) tuples where key is a value that appears
/// multiple times and count is an integer tracking how many times it appears
fn combine_with_count<K,C>(list: &[(K, C)]) -> Vec<(K, C)>
where K: Eq + std::hash::Hash + Copy,
      C: std::ops::AddAssign + Copy {
    let mut map = HashMap::new();

    list.iter().for_each(|item| {
        map.entry(item.0)
            .and_modify(|v| *v += item.1)
            .or_insert(item.1);
    });

    map.into_iter().collect::<Vec<(K,C)>>()
}

pub fn part2(input: &str) -> usize
{

    let data = Rectangle::from_char_str(input).unwrap();

    let start = data.iter_coord_and_data()
        .find(|(_, &c)| c == 'S')
        .map(|(pos, _)| pos)
        .unwrap();

    let splitter_positions = data.iter_coord_and_data()
        .filter(|(_, &c)| c == '^')
        .map(|(pos, _)| pos)
        .collect::<Vec<_>>();

    let mut beams_previous_row = vec![(start, 1)]; // Informs next iteration
    for row in 1..data.get_height() {
        let splitters_this_row = splitter_positions.iter()
            .map(|c| c.to_owned())
            .filter(|(beam_row, _)| *beam_row == row)
            .collect::<Vec<_>>();

        let beams_next_row = beams_previous_row.into_iter()
            .flat_map(|old_beam_info| {
                let beams = old_beam_info.1;
                let new_beam_pos = (old_beam_info.0.0 + 1, old_beam_info.0.1);
                if splitters_this_row.contains(&new_beam_pos) {
                    let beam_left =  ((new_beam_pos.0, new_beam_pos.1 - 1), beams);
                    let beam_right = ((new_beam_pos.0, new_beam_pos.1 + 1), beams);
                    vec![beam_left, beam_right]
                } else {
                    vec![(new_beam_pos, beams)]
                }
            })
            .collect::<Vec<((usize, usize), usize)>>();

        let beams_next_row = combine_with_count(&beams_next_row);
        beams_previous_row = beams_next_row;
    }

    beams_previous_row.iter()
        .map(|(_, count)| count)
        .sum()
}
