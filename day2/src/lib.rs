use itertools::Itertools;

// This was too easy, and we're not in a rush
//fn find_dividers(n: usize) -> Vec<usize> {
//    let mut dividers = Vec::new();
//    let mut maybe_div = n - 1;
//    while maybe_div > 0 {
//        if n %maybe_div == 0 {
//            dividers.push(maybe_div);
//        }
//        maybe_div -= 1;
//    }
//    //println!("find_dividers({n}) = {dividers:?}");
//    dividers
//}


// Iterators are more fun. Specially generic iterators
struct DividerIter<T> {
    n: T,
    next_divider: T
}

fn iter_dividers<T>(n: T) -> DividerIter<T>
where T: Copy
 {
    DividerIter{n, next_divider:  n}
}

impl<T> Iterator for DividerIter<T>
where T: std::cmp::PartialEq + std::ops::SubAssign + std::ops::Rem<Output = T> + From<u8> + Copy {
    type Item = T;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            if self.next_divider == 0.into() {
                return None
            } else {
                let divider = self.next_divider;
                self.next_divider -= 1.into();
                let remainder: T = self.n % divider;
                if remainder == 0.into() {
                    return Some(divider)
                }
            }
        }
    }
}
// ----------------------

pub fn part1(input: &str) -> u64
{
    let input_pairs: Vec<(u64, u64)> = input.split(',')
        .map( |range|
            range.split('-')
                .map( |n_str| n_str.parse::<u64>().expect("Number should be parseable") )
                .tuple_windows()
                .next()
                .expect("Range must contain exactly 2 values")
        )
        .collect();

    input_pairs.into_iter()
        .flat_map(|(n1, n2)| n1..=n2 )
        .map(|n| {
            let txt = n.to_string();
            let txt_len = txt.len();
            if txt_len % 2 == 1 {
                return 0;
            }
            let (lhs, rhs) = txt.split_at(txt_len/2);
            //println!("{lhs}-{rhs}");
            if lhs == rhs { n } else { 0 }
        })
        .sum()
}

pub fn part2(input: &str) -> u64
{
    let input_pairs: Vec<(u64, u64)> = input.split(',')
        .map( |range|
            range.split('-')
                .map( |n_str| n_str.parse::<u64>().expect("Number should be parseable") )
                .tuple_windows()
                .next()
                .expect("Range must contain exactly 2 values")
        )
        .collect();

    input_pairs.into_iter()
        .flat_map(|(n1, n2)| n1..=n2 )
        .filter(|n| {
            let txt = n.to_string();
            let txt_len = txt.len();
            //let dividers = find_dividers(txt_len);
            for block_size in iter_dividers(txt_len).skip(1) {
                // split string in groups of `block_size` characters if each block
                // is the same as the previos they are all the same, so this is a
                if txt.chars()
                    .chunks(block_size)
                    .into_iter()
                    .map(|chars| chars.collect::<String>() )
                    .all_equal()
                {
                    //println!("{n} has repeated pattern with block size {block_size}");
                    return true;
                }
            }
            false
        })
        //.inspect(|n| println!("N is {n}"))
        .sum()
}