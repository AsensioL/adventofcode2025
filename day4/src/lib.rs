use rectangle::{Rectangle, RectangularData};

pub fn part1(input: &str) -> usize
{
    // Parse input
    let r = Rectangle::from_char_str(input).unwrap();

    // Get positions (Row, Col) of each roll of paper
    let roll_positions: Vec<_> = r.iter_coord_and_data()
        .filter( |(_, &c)| c == '@' )
        .map(|(pos, _)| pos )
        .collect();

    //println!("{roll_positions:?}");

    let accessible_roll_positions: Vec<_>= roll_positions.into_iter()
        //.inspect(|p| println!("Looking at roll in {p:?}") )
        .filter(|p| {
            r.iter_coord_and_data_around_coord(p, 1)
                .filter(|(sp, _)| sp != p ) // skip self coordinate
                //.inspect(|(sp, sc)| println!("  surrounding p={sp:?} '{sc}'"))
                .filter(|(_, &sc)| sc == '@' ) // keep surrounding coordinates that are rolls
                .count() < 4
        })
        .collect();

    //println!("{}", r.to_string_with_changes(|pos, c| { if accessible_roll_positions.contains(&pos) { 'x' } else { c }}) );
    accessible_roll_positions.len()
}

pub fn part2(input: &str) -> usize
{
    let mut input = input.to_string();

    loop {
        // Parse input
        let r = Rectangle::from_char_str(&input).unwrap();

        // Get positions (Row, Col) of each roll of paper
        let roll_positions: Vec<_> = r.iter_coord_and_data()
            .filter( |(_, &c)| c == '@' )
            .map(|(pos, _)| pos )
            .collect();

        //println!("{roll_positions:?}");

        let accessible_roll_positions: Vec<_>= roll_positions.into_iter()
            //.inspect(|p| println!("Looking at roll in {p:?}") )
            .filter(|p| {
                r.iter_coord_and_data_around_coord(p, 1)
                    .filter(|(sp, _)| sp != p ) // skip self coordinate
                    //.inspect(|(sp, sc)| println!("  surrounding p={sp:?} '{sc}'"))
                    .filter(|(_, &sc)| sc == '@' ) // keep surrounding coordinates that are rolls
                    .count() < 4
            })
            .collect();

        if accessible_roll_positions.len() > 0 {
            input =  r.to_string_with_changes(|pos, c| { if accessible_roll_positions.contains(&pos) { 'x' } else { c }});
        }
        else {
            //println!("{input}");
            return r.iter_coord_and_data()
                .filter(|(_, &c)| c == 'x' )
                .count()
        }

    }
}
