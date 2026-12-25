// --- Part Two ---
//
// That worked perfectly! The Elves quickly locate all the contraptions,
// apparatuses, and gizmos they need.
//
// While they're loaded onto the train, you go to help the Elves looking for the
// remaining three types of things they need: thingamabobs, thingamajigs, and
// screws. One of the Elves vaguely recalls her grandfather complaining about
// how he had to walk all the way across the shed every time he needed a
// thingamajig, thingamabob, or a screw, since there were always so few
// containers of each.
//
// This time, you'll need to identify the three least common IDs in the list. In
// the example list above, the three least common IDs are 45, 78, and 55; these
// multiply together to produce 193050.
//
// Analyze your list of IDs again. What do you get if you multiply together the
// three IDs which appear least often?
use std::io;
use std::collections::{HashMap, BinaryHeap};
use aoc2026::nom_helpers::parse_u32;
use nom::{
    IResult,
    combinator::eof
};

// The number of most frequent IDs to multiply.
const ID_NUM:usize = 3;

fn main() {
    let lines = io::stdin().lines();
    let mut ids = HashMap::new();
    for line in lines {
        let n = parse_line(&line.unwrap());
        let id = ids.entry(n).or_insert(0);
        *id += 1;
    }

    let mut most_frequent = BinaryHeap::with_capacity(ID_NUM + 1);
    for (id, count) in ids.into_iter() {
        most_frequent.push((count, id));
        if most_frequent.len() >= ID_NUM + 1 {
            most_frequent.pop();
        }
    }

    let ids_mul:u64 = most_frequent.into_iter()
        .map(|(_count, id)| u64::from(id))
        .product();
    println!("{:?}", ids_mul);
}

/// Parse a line from the input.
fn parse_line(input: &str) -> u32 {
    let (_, n) = do_parse_line(input).unwrap();
    return n;
}

/// Parse a line from the input.
fn do_parse_line(input: &str) -> IResult<&str, u32> {
    let (input, n) = parse_u32(input)?;
    let (input, _) = eof(input)?;

    Ok((input, n))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Test that parsing a line from the input works.
    #[test]
    fn test_parse_line() {
        let parsed = parse_line("3");
        assert_eq!(parsed, 3);
    }

    /// Test that parsing a line from the input fails if line is not valid.
    #[test]
    #[should_panic]
    fn test_parse_line_invalid() {
        parse_line("34whatever");
    }

}
