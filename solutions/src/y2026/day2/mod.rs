use std::{collections::HashMap, ops::Index};

use crate::{AdventError, AdventProblem};

pub struct Day2;

const COLORS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

/**
 * Day 1: Dusty Shed
 */
impl AdventProblem for Day2 {
    type Answer = usize;

    fn run_part_1(&self, lines: Vec<String>) -> Result<Self::Answer, AdventError> {
        let dist = travel(&lines[0]);
        Ok(dist)
    }

    fn run_part_2(&self, lines: Vec<String>) -> Result<Self::Answer, AdventError> {
        Ok(0)
    }
}

fn travel(seq: &str) -> usize {
    let mut dist = 0;
    let mut pos = 0;

    for ch in seq.chars() {
        if let Some(i) = COLORS.iter().position(|x| x == &ch) {
            let mv;
            if i > pos {
                mv = i - pos;
            } else {
                mv = 6 + i - pos;
            }

            dist += mv;
            pos = i;
        }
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
}
