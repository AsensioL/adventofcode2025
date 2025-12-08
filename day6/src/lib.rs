use regex::Regex;

pub fn part1(input: &str) -> u64
{
    let numbers_re = Regex::new(r"(\d+)").unwrap();
    let operations_re = Regex::new(r"[+*]").unwrap();

    let numbers = input.lines()
        .map(|line| numbers_re.captures_iter(line)
            .map( |c| c[1].parse::<u64>().unwrap() )
            .collect::<Vec<_>>()
        )
        .filter(|c| !c.is_empty() ) // Remove empty  operators line
        .collect::<Vec<_>>();
    // println!("{numbers:?}");

    let operators = operations_re.captures_iter(input.lines().next_back().unwrap())
        .map(|c| c[0].chars().next().unwrap() )
        .collect::<Vec<_>>();
    // println!("{operators:?}");

    operators.into_iter()
        .enumerate()
        .map( |(idx, operator)| -> u64{
            match operator {
                '+' => numbers.iter().map( |row| row[idx] ).sum(),
                '*' => numbers.iter().map( |row| row[idx] ).product(),
                _ => panic!("Unreachable")
            }
        })
        .sum()
}

pub fn part2(input: &str) -> u64
{
    let operations_re = Regex::new(r"[+*]").unwrap();

    let operators = operations_re.captures_iter(input.lines().next_back().unwrap())
        .map(|c| c[0].chars().next().unwrap() )
        .collect::<Vec<_>>();
    // println!("{operators:?}");

    let character_table = input.lines()
        .map(|line| line.chars().collect::<Vec<_>>() )
        .collect::<Vec<_>>();

    let height = character_table.len() - 1; // skip the operator line
    let width = character_table[0].len();

    let mut all_numbers = Vec::new();
    let mut current_operation = Vec::new();
    for x in 0..width {
        let mut all_spaces = true; // Used to determine that all the number for this op have been parsed
        let mut current_number = 0; // The number corresponding to this column

        for y in 0..height {
            let c = character_table[y][x];
            if c != ' ' {
                all_spaces = false;
                // println!("Found digit {c}");
                current_number = current_number * 10 + c.to_digit(10).unwrap() as u64;
            }
        }

        // Avoid pushing columns that are all spaces because current_number will be 0, and that breaks the multiplication
        if !all_spaces {
            current_operation.push(current_number);
            // println!("Completed number {current_number}");
        }

        // When a column is all spaces (or the last column), that is the end of the current operation
        if all_spaces || x == width-1{
            all_numbers.push(current_operation);
            current_operation = Vec::new();
        }
    }

    //println!("{all_numbers:?}");

    operators.into_iter()
        .enumerate()
        .map( |(idx, operator)| -> u64{
            match operator {
                '+' => all_numbers[idx].iter().sum(),
                '*' => all_numbers[idx].iter().product(),
                _ => panic!("Unreachable")
            }
        })
        //.inspect(|s| println!("{s}"))
        .sum()
}