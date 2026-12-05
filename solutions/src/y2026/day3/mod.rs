use advent_common::floodfill::construct_grid;

use crate::{AdventError, AdventProblem};

pub struct Day3;

/**
 * --- Day 3: Foggy Forest ---
 * The train comes to a stop in a large, misty forest. The Elves are here for petrichor, and they need the highest
 * quality petrichor possible. The best petrichor comes from natural forests, but the Elves are having trouble
 * remembering whether this part of the forest is natural or artificial.
 *
 * The local afforestation protocols call for trees in artificial forests to be somewhat evenly spaced, causing them
 * to sometimes appear in predictable arrangements. Even if the forest has been left unattended for a while, these
 * predictable arrangements can sometimes still be detected.
 */
impl AdventProblem for Day3 {
    type Answer = usize;

    fn run_part_1(&self, lines: Vec<String>) -> Result<Self::Answer, AdventError> {
        let grid = construct_grid(&lines);
        let cnt = count_squares(&grid);
        Ok(cnt)
    }

    fn run_part_2(&self, _lines: Vec<String>) -> Result<Self::Answer, AdventError> {
        Ok(0)
    }
}

/**
 * For any given tree, let's assume WLOG that it is the top-left in a square configuration
 * at position (r, c) and check for any squares to the right in the same row r.
 *
 * e.g #           #
 *
 * Given these two trees, we compute the distance d between the two and check whether
 * (r+d, c) and (r+d, c+d) are also trees
 */
fn count_squares(grid: &[Vec<char>]) -> usize {
    let mut cnt = 0;
    let m = grid.len();

    for (r, row) in grid.iter().enumerate() {
        let trees = row
            .iter()
            .enumerate()
            .filter(|(_, &t)| t == '#')
            .map(|(c, _)| c)
            .collect::<Vec<_>>();

        let n = trees.len();
        for (i, &c1) in trees.iter().enumerate() {
            for j in (i + 1)..n {
                let c2 = trees[j];
                let d = c2 - c1;
                if r + d >= m {
                    continue;
                }

                if grid[r + d][c1] == '#' && grid[r + d][c2] == '#' {
                    cnt += 1;
                }
            }
        }
    }

    cnt
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_count_squares() {
        let cases = [
            ([".....", ".....", ".##..", ".##..", "....."], 1),
            (["#.###", ".##.#", "##.##", ".#.#.", ".##.#"], 1),
            (["#...#", ".....", ".....", ".....", "#...#"], 1),
            (["#.#.#", ".....", "#.#.#", ".....", "#.#.#"], 5),
            (["#####", "#####", "#####", "#####", "#####"], 30),
        ];

        for (lines, expected_cnt) in cases {
            let grid = construct_grid(&lines);
            assert_eq!(expected_cnt, count_squares(&grid));
        }
    }
}
