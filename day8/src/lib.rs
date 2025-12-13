use std::collections::HashMap;

use itertools::Itertools;
use regex::Regex;

type Point3 = (i64, i64, i64);

fn dist2(p1: Point3, p2: Point3) -> i64 {
    (p1.0-p2.0)*(p1.0-p2.0) + (p1.1-p2.1)*(p1.1-p2.1) + (p1.2-p2.2)*(p1.2-p2.2)
}

pub fn part1(input: &str, number_of_connections: usize) -> usize
{
    let re = Regex::new(r"(\d+),(\d+),(\d+)").unwrap();

    let mut numbers = re.captures_iter(input)
        .map(|c| c.iter()
            .skip(1)
            .map(|sc| sc.unwrap().as_str().parse::<i64>().unwrap())
            .collect_tuple::<Point3>()
            .expect("Could not turn into tuple")
        )
        .collect::<Vec<_>>();

    // println!("{numbers:?}");

    // Map all the distances
    let mut distances_map: HashMap<(Point3, Point3), i64> = HashMap::new();
    numbers.sort();
    for idx1 in 0..numbers.len() {
        for idx2 in idx1+1..numbers.len() {
            let p1 = numbers[idx1];
            let p2 = numbers[idx2];
            distances_map.entry((p1, p2)).insert_entry(dist2(p1, p2));
        }
    }

    // Map each node to a parent node
    let mut node_to_parent: HashMap<Point3, Point3> = HashMap::new();

    // Map each parent node to their subnodes
    // They start with all nodes being their own parents
    let mut parent_to_subset: HashMap<Point3, Vec<Point3>> = HashMap::from_iter(numbers.iter().map(|n| (*n, vec![*n])));

    // Iterate over each distance in the distance map (from smaller to greater)
    for ((p1, p2), _d) in distances_map.iter()
        .sorted_by_key(|(_, &d)| d)
        .take(number_of_connections)
    {
        let parent1 = *node_to_parent.entry(*p1)
            .or_insert(*p1);
        let parent2 = *node_to_parent.entry(*p2)
            .or_insert(*p2);

        // println!("Shortest junction is {p1:?} (belong to {parent1:?}) and {p2:?} (belongs to {parent2:?}) with distance {}", (*_d as f32).sqrt());

        if parent1 == parent2 {
            // Nothing to do
        }
        else {
            // Take all the children from Parent2
            let mut parent2_children = parent_to_subset.remove(&parent2).unwrap();

            // Update their parent info so they now point to Parent1
            parent2_children.iter()
                .for_each(|child| {
                    node_to_parent.entry(*child)
                        .and_modify(|parent| *parent = parent1 )
                        .or_insert(parent1);
                });

            // Add them to the children of Parent1
            parent_to_subset.entry(parent1)
                .and_modify(|v| v.append(&mut parent2_children))
                .or_insert_with(|| {
                    parent2_children.push(parent1);
                    parent2_children
                });
        }
        // println!("Circuits: {}. Circuit lengths: {:?}", parent_to_subset.len(), parent_to_subset.iter().map(|(_,v)| v.len()).collect::<Vec<_>>());
    }

    // Largest connections
    parent_to_subset.values()
        .map(|v| v.len() )
        .sorted()
        .rev()
        .take(3)
        .product()
}

pub fn part2(input: &str) -> i64
{
    let re = Regex::new(r"(\d+),(\d+),(\d+)").unwrap();

    let mut numbers = re.captures_iter(input)
        .map(|c| c.iter()
            .skip(1)
            .map(|sc| sc.unwrap().as_str().parse::<i64>().unwrap())
            .collect_tuple::<Point3>()
            .expect("Could not turn into tuple")
        )
        .collect::<Vec<_>>();

    // println!("{numbers:?}");

    // Map all the distances
    let mut distances_map: HashMap<(Point3, Point3), i64> = HashMap::new();
    numbers.sort();
    for idx1 in 0..numbers.len() {
        for idx2 in idx1+1..numbers.len() {
            let p1 = numbers[idx1];
            let p2 = numbers[idx2];
            distances_map.entry((p1, p2)).insert_entry(dist2(p1, p2));
        }
    }

    // Map each node to a parent node
    let mut node_to_parent: HashMap<Point3, Point3> = HashMap::new();

    // Map each parent node to their subnodes
    // They start with all nodes being their own parents
    let mut parent_to_subset: HashMap<Point3, Vec<Point3>> = HashMap::from_iter(numbers.iter().map(|n| (*n, vec![*n])));


    // Iterate over each distance in the distance map (from smaller to greater
    for ((p1, p2), _d) in distances_map.iter()
        .sorted_by_key(|(_, &d)| d)
    {
        let parent1 = *node_to_parent.entry(*p1)
            .or_insert(*p1);
        let parent2 = *node_to_parent.entry(*p2)
            .or_insert(*p2);

        // // println!("Shortest junction is {p1:?} (belong to {parent1:?}) and {p2:?} (belongs to {parent2:?}) with distance {}", (*_d as f32).sqrt());

        if parent1 == parent2 {
            // Nothing to do
        } else {
            // Take all the children from Parent2
            let mut parent2_children = parent_to_subset.remove(&parent2).unwrap();

            // Update their parent info so they now point to Parent1
            parent2_children.iter()
                .for_each(|child| {
                    node_to_parent.entry(*child)
                        .and_modify(|parent| *parent = parent1 )
                        .or_insert(parent1);
                });

            // Add them to the children of Parent1
            parent_to_subset.entry(parent1)
                .and_modify(|v| v.append(&mut parent2_children))
                .or_insert_with(|| {
                    parent2_children.push(parent1);
                    parent2_children
                });
        }
        // println!("Circuits: {}. Circuit lengths: {:?}", parent_to_subset.len(), parent_to_subset.iter().map(|(_,v)| v.len()).collect::<Vec<_>>());

        // When they all belong under the same parent, stop and return the challenge answer
        if parent_to_subset.len() == 1 {
            return p1.0 * p2.0
        }
    }

    -1
}
