use crate::{AdventError, AdventProblem};
use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
};

pub struct Day1;

/**
 * Day 1: Dusty Shed
 */
impl AdventProblem for Day1 {
    type Answer = u32;

    /**
     * Part 1: Use a min-heap of size 3 to keep track of the 3 most common IDs
     * in the list of integers
     */
    fn run_part_1(&self, lines: Vec<String>) -> Result<Self::Answer, AdventError> {
        let mut min_heap = BinaryHeap::new();
        let mut frequencies = HashMap::<u32, usize>::new();

        for line in lines {
            let num = line.parse::<u32>()?;
            *frequencies.entry(num).or_default() += 1;
        }

        for (num, freq) in &frequencies {
            min_heap.push(Reverse((freq, num)));

            if min_heap.len() > 3 {
                min_heap.pop();
            }
        }

        let mut total = 1;
        while !min_heap.is_empty() {
            let (_, num) = min_heap.pop().unwrap().0;
            total *= num;
        }

        Ok(total)
    }

    /**
     * Part 1: Use a max-heap of size 3 to keep track of the 3 most common IDs
     * in the list of integers
     */
    fn run_part_2(&self, lines: Vec<String>) -> Result<Self::Answer, AdventError> {
        let mut max_heap = BinaryHeap::new();
        let mut frequencies = HashMap::<u32, usize>::new();

        for line in lines {
            let num = line.parse::<u32>()?;
            *frequencies.entry(num).or_default() += 1;
        }

        for (num, freq) in &frequencies {
            max_heap.push((freq, num));

            if max_heap.len() > 3 {
                max_heap.pop();
            }
        }

        let mut total = 1;
        while !max_heap.is_empty() {
            let (_, num) = max_heap.pop().unwrap();
            total *= num;
        }

        Ok(total)
    }
}
