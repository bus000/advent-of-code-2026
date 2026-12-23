// --- Day 1: Dusty Shed ---
//
// "So, you know how we've been having such bad weather?" The Elf's hat is
// almost blown off her head as she leads you further into the outskirts of the
// North Pole complex. "The planes haven't been able to fly for a while, which
// means we're getting quite low on supplies. If we don't get new parts soon, we
// won't have time to make all the presents for Christmas!"
//
// She leads you around a corner and toward a building you've never been inside.
// "Of course, we haven't always used planes." You almost trip over a long piece
// of metal as she slowly pushes open a rusty door on the side of the building.
// It takes your vision a few moments to adjust to the darkness; at first, all
// you can make out is dust and cobwebs.
//
// "That brings us to our backup plan." You finally manage to resolve the large
// machine in the middle of the room: it's a giant Christmas train! Elves are
// hurriedly cleaning, organizing, loading, and otherwise preparing the train
// for immediate departure.
//
// The Elf carefully leads you through the chaos. "There's an old rail network
// that reaches enough of the important facilities near here to get us what we
// need, if you're quick." Clearly, the Elves have already decided that you will
// be going on this mission.
//
// To save Christmas, the Elves need you to return with the supplies they need
// by December 12th.
//
// Collect stars by solving puzzles. Two puzzles will be made available on each
// day; the second puzzle is unlocked when you complete the first. Each puzzle
// grants one star. Good luck!
//
// There are only six more types of things that the Elves need to find and load
// on the train before it can depart. All of the crates, tanks, boxes, and bins
// are labeled with the ID number of the type of thing they contain; the Elves
// have even found a list of each container's ID number (your puzzle input) for
// you to reference.
//
// Unfortunately, although there was clearly a careful inventory management
// system at work here once, those records seem to have been lost, and so nobody
// remembers what each ID actually means.
//
// You approach a group of Elves searching for the contraptions, gizmos, and
// apparatuses. They have had no luck searching through the hundreds of crates,
// but one of the Elves seems to recall that they used to have a lot of
// apparatuses and gizmos and contraptions.
//
// Maybe there's a faster way to find what they're looking for: identify the
// three most common IDs in the list. For example:
//
//    57
//    57
//    55
//    57
//    76
//    78
//    57
//    45
//    43
//    78
//    43
//    76
//    43
//    78
//    57
//    45
//    57
//    76
//    43
//    43
//    76
//
// In this list, the three most common IDs are 76, 57, and 43. Surely, these are
// the IDs for the gizmos, contraptions, and apparatuses! (Multiplying these IDs
// together gives 186276.)
//
// Analyze your list of IDs. What do you get if you multiply together the three
// IDs which appear most often?
use std::io;
use std::collections::{HashMap, BinaryHeap};
use std::cmp::Reverse;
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
        most_frequent.push(Reverse((count, id)));
        if most_frequent.len() >= ID_NUM + 1 {
            most_frequent.pop();
        }
    }

    let ids_mul:u64 = most_frequent.into_iter()
        .map(|Reverse((_count, id))| u64::from(id))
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
