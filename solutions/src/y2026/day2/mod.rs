use crate::{AdventError, AdventProblem};

pub struct Day2;

const COLORS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

/**
 * Day 2: Fulminating Farmland
 *
 * The waypoints appear in a repeating pattern of six colors: red (r), orange (o), yellow (y), green (g), blue (b), and violet (v).
 * The robot starts at a red waypoint. So, the first few waypoints look like this: roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv...
 * The robot has a program (your puzzle input) which tells it which color of waypoint to go to next. The robot always goes to the very
 * next waypoint of the indicated color. So, if the robot were at a red waypoint, an instruction of o would cause it to travel a distance
 * of 1 (to the waypoint directly in front of it), while an instruction of r would cause it to travel a distance of 6 before it found
 * the next red waypoint.
 */
impl AdventProblem for Day2 {
    type Answer = usize;

    fn run_part_1(&self, lines: Vec<String>) -> Result<Self::Answer, AdventError> {
        let dist = travel(&lines[0]);
        Ok(dist)
    }

    fn run_part_2(&self, lines: Vec<String>) -> Result<Self::Answer, AdventError> {
        let dist = rearrange(&lines[0]);
        Ok(dist)
    }
}

fn travel(seq: &str) -> usize {
    let mut dist = 0;
    let mut pos = 0;

    for ch in seq.chars() {
        if let Some(nxt) = COLORS.iter().position(|x| x == &ch) {
            dist += compute_dist(pos, nxt);
            pos = nxt;
        }
    }

    dist
}

/**
 * Computes the distance to travel from character at position
 * start to end in a circular sequence of roygbv
 */
fn compute_dist(start: usize, end: usize) -> usize {
    if end > start {
        end - start
    } else {
        6 + end - start
    }
}

/**
 * Use a greedy approach picking the current letter until there are no instances left
 * Then traverse to the character that is furthest away to maximize distance
 *
 * Given example vrvbvg and starting position r, the optimal solution will
 * compute frequencies [r: 1, o: 0, y: 0, g: 1, b: 1, v: 3] for a total distance of 33
 *
 * move to farthest position r: 6
 * move to farthest position v: 5
 * exhaust remaining v (3-1): 12
 * move to farthest b: 5
 * move to farthest g: 5
 *
 */
fn rearrange(seq: &str) -> usize {
    let mut freq = [0; 6];
    for ch in seq.chars() {
        if let Some(i) = COLORS.iter().position(|x| x == &ch) {
            freq[i] += 1;
        }
    }

    let mut pos = 0;
    let mut rem = freq.iter().sum::<usize>();
    let mut dist = 0;

    while rem > 0 {
        // Find space furthest away with characters remaining
        let mut furthest = pos;
        while freq[furthest] == 0 {
            if furthest == 0 {
                furthest = 5;
            } else {
                furthest -= 1;
            }
        }

        // Travel from pos -> furthest, then repeat traveling to furthest (freq - 1) times
        dist += compute_dist(pos, furthest);
        dist += 6 * (freq[furthest] - 1);

        pos = furthest;
        rem -= freq[furthest];
        freq[furthest] = 0;
    }

    dist
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn sample_part_1() {
        let cases = [
            ("obbvb", 16),
            ("roygbv", 11),
            ("vbgyor", 30),
            ("vvvvvv", 35),
        ];

        for (seq, expected) in cases {
            assert_eq!(expected, travel(seq));
        }
    }

    #[test]
    fn sample_part_2() {
        let cases = [
            ("rybryb", 32),
            ("vrvbvg", 33),
            ("groovyyoyo", 55),
            ("roygbvroygbvroygbv", 103),
        ];

        for (seq, expected) in cases {
            assert_eq!(expected, rearrange(seq));
        }
    }
}
