pub fn part1(input: &str) -> u32
{
    let rows = input.lines()
        .map(|line| line.chars()
            .map(|c| c.to_digit(10).expect("Character should be a number"))
            .collect::<Vec<_>>()
        )
        .collect::<Vec<_>>();

    rows.iter()
        .map(|row| {
            // Find the first number, which is the highest number that is not on the rightmost column
            let n1 = *row.iter().rev().skip(1).max().unwrap();
            // Find the leftmost position of this high number in the row
            let n1_pos = row.iter().enumerate().find(|(_, &n)| n == n1).unwrap().0;
            // Get highest number to the right of the high number
            let n2 = *row.iter().skip(n1_pos+1).max().unwrap();
            n1 * 10 + n2
        })
        .sum()
}

fn find_highest_number_and_pos_with_n_numbers_to_the_right(v: &[u64], n: usize) -> (u64, usize) {
    // Find the first number, which is the highest number that is not on the rightmost column
    let n1 = *v.iter().rev().skip(n).max().expect("Vector is smaller than the numbers to the right");
    // Find the leftmost position of this high number in the row
    let n1_pos = v.iter().enumerate().find(|(_, &n)| n == n1).unwrap().0;
    (n1, n1_pos)
}

pub fn part2(input: &str) -> u64
{
    let rows = input.lines()
        .map(|line| line.chars()
            .map(|c| c.to_digit(10).expect("Character should be a number") as u64 )
            .collect::<Vec<_>>()
        )
        .collect::<Vec<_>>();

    rows.iter()
        .map(|row| {
            let mut left_offset = 0;
            let mut size_left = 12;
            let mut numbers = Vec::new();

            while size_left > 0 {
                // Find a digit, which is the highest digit and has enough digits to the right, put it on the vector
                size_left -= 1;
                let (n1, n1_pos) = find_highest_number_and_pos_with_n_numbers_to_the_right(&row[left_offset..], size_left);
                numbers.push(n1);
                left_offset += n1_pos + 1;

                // println!("  {n1}, {n1_pos}");
            }

            // Combine the digits
            numbers.into_iter().fold(0, |acc, next| acc * 10 + next )
        })
        //.inspect(|n| println!("{n}"))
        .sum()
}