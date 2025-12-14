use std::{collections::HashMap, iter::once};

use itertools::Itertools;

type Point2 = (i64, i64);

fn area(p1: &Point2, p2: &Point2) -> i64 {
    let prod = ((p2.0 - p1.0).abs() + 1) * ((p2.1 - p1.1).abs() + 1);
    if prod >= 0 { prod } else { -prod }
}

pub fn part1(input: &str) -> i64
{
    let numbers = input.lines()
        .map(|line| {
            line.split(',')
                .map(|n| n.parse::<i64>().unwrap() )
                .collect_tuple::<Point2>()
                .unwrap()
        })
        .sorted()
        .collect::<Vec<_>>();

    // Iterate over every pair and put them on a dict
    let mut sizes: HashMap<(Point2,Point2), i64> = HashMap::new();
    for idx1 in 0..numbers.len() {
        for idx2 in idx1+1..numbers.len() {
            let p1 = numbers[idx1];
            let p2 = numbers[idx2];
            sizes.entry((p1,p2)).insert_entry( area(&p1, &p2) );
        }
    }

    *sizes.values().max().unwrap()
}

fn irange(n1: i64, n2: i64) -> std::ops::RangeInclusive<i64> {
    if n1 <= n2 {
        n1..=n2
    } else {
        n2..=n1
    }
}

fn nirange(n1: i64, n2: i64) -> std::ops::Range<i64> {
    if n1 <= n2 {
        n1..n2
    } else {
        n2..n1
    }
}

fn point_inside_polygon(p: Point2, v: &Vec<Point2>) -> bool {
    // Horizontal line approach
    // Count how many times a segment crosses the horizontal line between
    // (P.x, P.y) and (+Inf, P.y)
    let mut crossings = 0;
    for (&s0, &s1) in v.iter().chain(once(&v[0])).tuple_windows() {
        // Handle overlaps
        if s0.1 == s1.1 {
            // if the segment is horizontal and the point is on it, count it as inside polygon
            if (s0.1 == p.1) && irange(s0.0, s1.0).contains(&p.0) {
                return true
            }
        }
        else {
            assert!(s0.0 == s1.0);
            // if the segment is vertical and the point is on it, count it as inside polygon
            if (s0.0 == p.0) && irange(s0.1,s1.1).contains(&p.1) {
                return true
            }
        }

        // Handle main logic
        // Only segments that are vertical can cross
        // the point's Y needs to be inside the segment Ys
        if (s0.0 == s1.0) && nirange(s0.1, s1.1).contains(&p.1) && (s1.0 > p.0) {
            crossings += 1;
        }
    }

    // An odd number of crossings means that the point was inside
    crossings % 2 == 1
}

fn rectangle_border_points(p1: Point2, p4: Point2) -> Vec<Point2>{
    let (x0, x1) = if p1.0 <= p4.0 { (p1.0, p4.0) } else { (p4.0, p1.0) };
    let (y0, y1) = if p1.1 <= p4.1 { (p1.1, p4.1) } else { (p4.1, p1.1) };

    let mut points = vec![];
    points.extend( (x0..x1).map( |x| (x, y0) ) );
    points.extend( (y0..y1).map( |y| (x1, y) ) );
    points.extend( (x0..=x1).rev().map( |x| (x, y1) ) );
    points.extend( (y0+1..y1).rev().map( |y| (x0, y) ) );
    points
}

pub fn part2(input: &str) -> i64
{
    // Hacky
    let numbers = input.lines()
        .map(|line| {
            line.split(',')
                .map(|n| n.parse::<i64>().unwrap() )
                .collect_tuple::<Point2>()
                .unwrap()
        })
        .collect::<Vec<_>>();

    // Let's see how bad the situation is
    // println!("Total points: {}", numbers.len());
    // println!("Max X: {}", numbers.iter().map(|(x,_)| x).max().unwrap());
    // println!("Max Y: {}", numbers.iter().map(|(_,y)| y).max().unwrap());

    // Iterate over every pair and put them on a (point1,point2,area)
    let mut sizes: Vec<(Point2, Point2, i64)> = Vec::new();
    for idx1 in 0..numbers.len() {
        for idx2 in idx1+1..numbers.len() {
            let p1 = numbers[idx1];
            let p2 = numbers[idx2];
            sizes.push( (p1, p2, area(&p1, &p2)) );
        }
    }

    // Order the sizes in decreasing order
    sizes.sort_by_key(|(_, _, area)| -area);

    for (p0, p1, area) in sizes.iter() {
        // Shortcut the process, by checking opposite corners first
        let p3 = (p0.0, p1.1);
        let p4 = (p1.0, p0.1);

        // If none of the points are outside the polygon
        if once(p3)
            .chain(once(p4))
            .chain(rectangle_border_points(*p0, *p1).into_iter()) // Just to check the perimeter
            .all(|p| point_inside_polygon(p, &numbers))
        {
            return *area
        }
    }

    -1
}

#[cfg(test)]
mod tests {
    use std::vec;
    use super::*;

    #[test]
    fn test_crossings_convex() {
        // 2 +-+
        // 1 | |
        // 0 +-+
        //   0123
        let v = vec![(0, 0), (2,0), (2, 2), (0, 2)];
        assert_eq!(point_inside_polygon((-1,-1), &v), false);
        assert_eq!(point_inside_polygon((-1,0), &v), false);
        assert_eq!(point_inside_polygon((-1,1), &v), false);
        assert_eq!(point_inside_polygon((-1,2), &v), false);
        assert_eq!(point_inside_polygon((-1,3), &v), false);
        assert_eq!(point_inside_polygon((0,-1), &v), false);
        assert_eq!(point_inside_polygon((0,0), &v), true);
        assert_eq!(point_inside_polygon((0,1), &v), true);
        assert_eq!(point_inside_polygon((0,2), &v), true);
        assert_eq!(point_inside_polygon((0,3), &v), false);
        assert_eq!(point_inside_polygon((1,-1), &v), false);
        assert_eq!(point_inside_polygon((1,0), &v), true);
        assert_eq!(point_inside_polygon((1,1), &v), true);
        assert_eq!(point_inside_polygon((1,2), &v), true);
        assert_eq!(point_inside_polygon((1,3), &v), false);
        assert_eq!(point_inside_polygon((2,-1), &v), false);
        assert_eq!(point_inside_polygon((2,0), &v), true);
        assert_eq!(point_inside_polygon((2,1), &v), true);
        assert_eq!(point_inside_polygon((2,2), &v), true);
        assert_eq!(point_inside_polygon((2,3), &v), false);
        assert_eq!(point_inside_polygon((3,-1), &v), false);
        assert_eq!(point_inside_polygon((3,0), &v), false);
        assert_eq!(point_inside_polygon((3,1), &v), false);
        assert_eq!(point_inside_polygon((3,2), &v), false);
        assert_eq!(point_inside_polygon((3,3), &v), false);
    }


    #[test]
    fn test_crossings_slightly_concave() {
        // 3 ++
        // 2 ||
        // 1 |+-+
        // 0 +--+
        //   01234
        let v = vec![(0, 0), (3,0), (3, 1), (1, 1), (1, 3), (0, 3)];
        assert_eq!(point_inside_polygon((-1,-1), &v), false);
        assert_eq!(point_inside_polygon((-1,0), &v), false);
        assert_eq!(point_inside_polygon((-1,1), &v), false);
        assert_eq!(point_inside_polygon((-1,2), &v), false);
        assert_eq!(point_inside_polygon((-1,3), &v), false);
        assert_eq!(point_inside_polygon((-1,4), &v), false);
        assert_eq!(point_inside_polygon((0,-1), &v), false);
        assert_eq!(point_inside_polygon((0,0), &v), true);
        assert_eq!(point_inside_polygon((0,1), &v), true);
        assert_eq!(point_inside_polygon((0,2), &v), true);
        assert_eq!(point_inside_polygon((0,3), &v), true);
        assert_eq!(point_inside_polygon((0,4), &v), false);
        assert_eq!(point_inside_polygon((1,-1), &v), false);
        assert_eq!(point_inside_polygon((1,0), &v), true);
        assert_eq!(point_inside_polygon((1,1), &v), true);
        assert_eq!(point_inside_polygon((1,2), &v), true);
        assert_eq!(point_inside_polygon((1,3), &v), true);
        assert_eq!(point_inside_polygon((1,4), &v), false);
        assert_eq!(point_inside_polygon((2,-1), &v), false);
        assert_eq!(point_inside_polygon((2,0), &v), true);
        assert_eq!(point_inside_polygon((2,1), &v), true);
        assert_eq!(point_inside_polygon((2,2), &v), false);
        assert_eq!(point_inside_polygon((2,3), &v), false);
        assert_eq!(point_inside_polygon((2,4), &v), false);
        assert_eq!(point_inside_polygon((3,-1), &v), false);
        assert_eq!(point_inside_polygon((3,0), &v), true);
        assert_eq!(point_inside_polygon((3,1), &v), true);
        assert_eq!(point_inside_polygon((3,2), &v), false);
        assert_eq!(point_inside_polygon((3,3), &v), false);
        assert_eq!(point_inside_polygon((3,4), &v), false);
        assert_eq!(point_inside_polygon((4,-1), &v), false);
        assert_eq!(point_inside_polygon((4,0), &v), false);
        assert_eq!(point_inside_polygon((4,1), &v), false);
        assert_eq!(point_inside_polygon((4,2), &v), false);
        assert_eq!(point_inside_polygon((4,4), &v), false);
    }


    #[test]
    fn test_crossings_more_concave() {
        // 5 +--+ +-+
        // 4 |##| |#|
        // 3 |##+-+#|
        // 2 |######|
        // 1 |######|
        // 0 +------+
        //   01234567
        let v = vec![(0, 0), (7,0), (7, 5), (5, 5), (5, 3), (3, 3), (3, 5), (0, 5)];
        assert_eq!(point_inside_polygon((-1, 3), &v), false);
        assert_eq!(point_inside_polygon((0, 3), &v), true);
        assert_eq!(point_inside_polygon((1, 3), &v), true);
        assert_eq!(point_inside_polygon((2, 3), &v), true);
        assert_eq!(point_inside_polygon((3, 3), &v), true);
        assert_eq!(point_inside_polygon((4, 3), &v), true);
        assert_eq!(point_inside_polygon((5, 3), &v), true);
        assert_eq!(point_inside_polygon((6, 3), &v), true);
        assert_eq!(point_inside_polygon((7, 3), &v), true);
        assert_eq!(point_inside_polygon((8, 3), &v), false);

        assert_eq!(point_inside_polygon((-1, 4), &v), false);
        assert_eq!(point_inside_polygon((0, 4), &v), true);
        assert_eq!(point_inside_polygon((1, 4), &v), true);
        assert_eq!(point_inside_polygon((2, 4), &v), true);
        assert_eq!(point_inside_polygon((3, 4), &v), true);
        assert_eq!(point_inside_polygon((4, 4), &v), false);
        assert_eq!(point_inside_polygon((5, 4), &v), true);
        assert_eq!(point_inside_polygon((6, 4), &v), true);
        assert_eq!(point_inside_polygon((7, 4), &v), true);
        assert_eq!(point_inside_polygon((8, 4), &v), false);

        assert_eq!(point_inside_polygon((-1, 5), &v), false);
        assert_eq!(point_inside_polygon((0, 5), &v), true);
        assert_eq!(point_inside_polygon((1, 5), &v), true);
        assert_eq!(point_inside_polygon((2, 5), &v), true);
        assert_eq!(point_inside_polygon((3, 5), &v), true);
        assert_eq!(point_inside_polygon((4, 5), &v), false);
        assert_eq!(point_inside_polygon((5, 5), &v), true);
        assert_eq!(point_inside_polygon((6, 5), &v), true);
        assert_eq!(point_inside_polygon((7, 5), &v), true);
        assert_eq!(point_inside_polygon((8, 5), &v), false);

        assert_eq!(point_inside_polygon((-1, 6), &v), false);
        assert_eq!(point_inside_polygon((0, 6), &v), false);
        assert_eq!(point_inside_polygon((1, 6), &v), false);
        assert_eq!(point_inside_polygon((2, 6), &v), false);
        assert_eq!(point_inside_polygon((3, 6), &v), false);
        assert_eq!(point_inside_polygon((4, 6), &v), false);
        assert_eq!(point_inside_polygon((5, 6), &v), false);
        assert_eq!(point_inside_polygon((6, 6), &v), false);
        assert_eq!(point_inside_polygon((7, 6), &v), false);
        assert_eq!(point_inside_polygon((8, 6), &v), false);
    }

    #[test]
    fn test_rectangle_border_points() {
        let calc = rectangle_border_points((0,0), (3,3)).sort();
        let expected = [
            (0,0),(1,0),(2,0),(3,0),
            (0,1),            (3,1),
            (0,2),            (3,2),
            (0,3),(1,3),(2,3),(3,3),].sort();
        assert_eq!(calc, expected);
    }
}