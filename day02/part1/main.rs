// --- Day 2: Fulminating Farmland ---
//
// You ride the train to its first stop: a large farm surrounded by fields. The
// Elves explain that you're not actually here for anything the farm grows;
// apparently, this farm also collects thunder from passing storms. This
// explains the surprisingly rumbly crates being loaded onto the train.
//
// In an attempt to distance yourself from the noise, you take a walk and
// explore some of the farm. After a few minutes, you come across some Elves
// tinkering with an interesting-looking robot.
//
// From a brief conversation, you learn that the robot's job is to follow a long
// series of colorful waypoints, automatically watering, fertilizing, and
// weeding as it travels. The Elves are trying to figure out how far the robot's
// current program will take it.
//
// The waypoints appear in a repeating pattern of six colors: red (r), orange
// (o), yellow (y), green (g), blue (b), and violet (v). The robot starts at a
// red waypoint. So, the first few waypoints look like this:
//
//   roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv...
//
// The robot has a program (your puzzle input) which tells it which color of
// waypoint to go to next. The robot always goes to the very next waypoint of
// the indicated color. So, if the robot were at a red waypoint, an instruction
// of o would cause it to travel a distance of 1 (to the waypoint directly in
// front of it), while an instruction of r would cause it to travel a distance
// of 6 before it found the next red waypoint.
//
// For example, using ^ to mark the robot's current position, suppose the robot
// had a program of obbvb:
//
//   roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
//   ^ initial robot position
//
//   roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
//    ^ robot travels distance 1 to next orange waypoint
//
//   roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
//       ^ robot travels distance 3 to next blue waypoint
//
//   roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
//             ^ robot travels distance 6 to next blue waypoint
//
//   roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
//              ^ robot travels distance 1 to next violet waypoint
//
//   roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
//                   ^ robot travels distance 5 to next blue waypoint
//
// After these instructions, the robot has traveled a total distance of 16.
//
// Here are a few more examples:
//
// * A robot with program roygbv would travel a total distance of 11.
// * A robot with program vbgyor would travel a total distance of 30.
// * A robot with program vvvvvv would travel a total distance of 35.
//
// However, the robot's actual program is much longer. Starting at a red
// waypoint, what distance would the program cause the robot to travel?
use std::io;
use std::io::Read;

/// Different colors the robot can stand at.
///
/// +--------+--------+--------+--------+--------+--------+--------+
/// |        | Red    | Orange | Yellow | Green  | Blue   | Violet |
/// +--------+--------+--------+--------+--------+--------+--------+
/// | Red    |   6    |   1    |   2    |   3    |   4    |   5    |
/// +--------+--------+--------+--------+--------+--------+--------+
/// | Orange |   5    |   6    |   1    |   2    |   3    |   4    |
/// +--------+--------+--------+--------+--------+--------+--------+
/// | Yellow |   4    |   5    |   6    |   1    |   2    |   3    |
/// +--------+--------+--------+--------+--------+--------+--------+
/// | Green  |   3    |   4    |   5    |   6    |   1    |   2    |
/// +--------+--------+--------+--------+--------+--------+--------+
/// | Blue   |   2    |   3    |   4    |   5    |   6    |   1    |
/// +--------+--------+--------+--------+--------+--------+--------+
/// | Violet |   1    |   2    |   3    |   4    |   5    |   6    |
/// +--------+--------+--------+--------+--------+--------+--------+
#[derive(Copy, Clone)]
enum Color {
    RED,
    ORANGE,
    YELLOW,
    GREEN,
    BLUE,
    VIOLET,
}

impl Color {
    fn index(&self) -> i64 {
        match *self {
            Color::RED => 0,
            Color::ORANGE => 1,
            Color::YELLOW => 2,
            Color::GREEN => 3,
            Color::BLUE => 4,
            Color::VIOLET => 5,
        }
    }
}

/// Number of colors in rotation.
const COLOR_NUM: usize = 6;

fn main() -> io::Result<()> {
    let mut from = Color::RED;
    let mut traveled = 0;
    for byte in io::stdin().bytes() {
        let to = match byte? {
            b'r' => Color::RED,
            b'o' => Color::ORANGE,
            b'y' => Color::YELLOW,
            b'g' => Color::GREEN,
            b'b' => Color::BLUE,
            b'v' => Color::VIOLET,
            b' ' => continue,
            b'\n' => continue,
            other => panic!("Invalid color byte: {other:#x}"),
        };
        traveled += dist_from_to(from, to);
        from = to;
    }

    println!("{:?}", traveled);
    Ok(())
}

/// Distance from a color to another color.
fn dist_from_to(from: Color, to: Color) -> i64 {
    let color_num = COLOR_NUM.try_into().unwrap();
    let distance = (to.index() - from.index()).rem_euclid(color_num);
    if distance == 0 { 6 } else { distance }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Color;

    /// Test that the distance function works for a couple of examples.
    #[test]
    fn test_dist_from_to() {
        assert_eq!(dist_from_to(Color::RED, Color::RED), 6);
        assert_eq!(dist_from_to(Color::RED, Color::ORANGE), 1);
        assert_eq!(dist_from_to(Color::RED, Color::BLUE), 4);
        assert_eq!(dist_from_to(Color::BLUE, Color::RED), 2);
        assert_eq!(dist_from_to(Color::GREEN, Color::VIOLET), 2);
        assert_eq!(dist_from_to(Color::GREEN, Color::ORANGE), 4);
    }

}
